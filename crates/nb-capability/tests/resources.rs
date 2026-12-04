//! Ensayos aislados de nb-capability; las respuestas de fixtures no se anuncian como capacidades reales.

mod support;

use nb_capability::{OwnedResource, ResourceEvent, Subscription};
use nb_protocol::{
    MAX_REQUEST_ID,
    capability::{ChangeResult, ResourceError},
};
use std::{
    sync::{Arc, Barrier, atomic::Ordering},
    thread,
    time::Duration,
};
use support::{Fixture, key};

fn next(subscription: &mut Subscription<i64>) -> ResourceEvent<i64> {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap()
        .block_on(async { tokio::time::timeout(Duration::from_secs(1), subscription.next()).await })
        .unwrap()
        .unwrap()
}

#[test]
fn solo_se_publica_el_estado_que_el_propietario_ha_confirmado_en_sqlite() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let (initial, mut subscription) = resource.subscribe().unwrap();
    assert!(matches!(
        resource.compare_and_set(&initial.revision, 10).unwrap(),
        ChangeResult::Applied(_)
    ));
    assert_eq!(fixture.stored(), (1, 10));
    let ResourceEvent::Confirmed(current) = next(&mut subscription) else {
        panic!("estado confirmado esperado");
    };
    assert_eq!(current.value, 10);
    assert_eq!(current.revision.sequence.get(), 1);
}

#[test]
fn dos_escritores_con_la_misma_revision_no_se_sobrescriben() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let revision = resource.read().unwrap().revision.clone();
    let barrier = Arc::new(Barrier::new(3));
    let workers: Vec<_> = [10, 20]
        .into_iter()
        .map(|value| {
            let resource = resource.clone();
            let revision = revision.clone();
            let barrier = barrier.clone();
            thread::spawn(move || {
                barrier.wait();
                resource.compare_and_set(&revision, value).unwrap()
            })
        })
        .collect();
    barrier.wait();
    let outcomes: Vec<_> = workers
        .into_iter()
        .map(|worker| worker.join().unwrap())
        .collect();
    assert_eq!(
        outcomes
            .iter()
            .filter(|o| matches!(o, ChangeResult::Applied(_)))
            .count(),
        1
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|o| matches!(o, ChangeResult::Conflict(_)))
            .count(),
        1
    );
    assert_eq!(fixture.stored().0, 1);
}

#[test]
fn volver_al_mismo_valor_no_revalida_una_revision_antigua() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let initial = resource.read().unwrap();
    resource.compare_and_set(&initial.revision, 10).unwrap();
    let changed = resource.read().unwrap();
    resource
        .compare_and_set(&changed.revision, initial.value)
        .unwrap();
    assert_eq!(resource.read().unwrap().value, initial.value);
    assert!(matches!(
        resource.compare_and_set(&initial.revision, 20).unwrap(),
        ChangeResult::Conflict(_)
    ));
    assert_eq!(fixture.stored(), (2, initial.value));
}

#[test]
fn el_adaptador_recomprueba_la_revision_en_la_transaccion_ante_otro_escritor() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let revision = resource.read().unwrap().revision.clone();
    fixture.race.store(true, Ordering::SeqCst);
    let ChangeResult::Conflict(current) = resource.compare_and_set(&revision, 10).unwrap() else {
        panic!("conflicto esperado");
    };
    assert_eq!(current.value, 77);
    assert_eq!(fixture.stored(), (1, 77));
}

#[test]
fn instantanea_y_suscripcion_no_pierden_un_cambio_inmediatamente_posterior() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let (initial, mut subscription) = resource.subscribe().unwrap();
    let writer = resource.clone();
    let revision = initial.revision.clone();
    thread::spawn(move || writer.compare_and_set(&revision, 5).unwrap())
        .join()
        .unwrap();
    assert_eq!(initial.value, 0);
    let ResourceEvent::Confirmed(current) = next(&mut subscription) else {
        panic!("cambio esperado");
    };
    assert_eq!(current.value, 5);
}

#[test]
fn un_consumidor_lento_obtiene_el_ultimo_estado_sin_acumular_una_cola() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let (_, mut subscription) = resource.subscribe().unwrap();
    for value in 1..=20 {
        let revision = resource.read().unwrap().revision.clone();
        resource.compare_and_set(&revision, value).unwrap();
    }
    let ResourceEvent::Confirmed(current) = next(&mut subscription) else {
        panic!("cambio esperado");
    };
    assert_eq!(current.value, 20);
    assert!(!subscription.has_changed().unwrap());
}

#[test]
fn un_noop_o_entrada_invalida_no_incrementan_revision_ni_notifican_cambios() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let (initial, subscription) = resource.subscribe().unwrap();
    assert!(matches!(
        resource.compare_and_set(&initial.revision, 0).unwrap(),
        ChangeResult::Unchanged(_)
    ));
    assert_eq!(
        resource.compare_and_set(&initial.revision, -1),
        Err(ResourceError::InvalidInput)
    );
    assert_eq!(fixture.stored(), (0, 0));
    assert!(!subscription.has_changed().unwrap());
}

#[test]
fn fallar_antes_del_commit_revierte_dato_y_revision_y_publica_indisponibilidad() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let (initial, mut subscription) = resource.subscribe().unwrap();
    fixture.fault.store(1, Ordering::SeqCst);
    assert_eq!(
        resource.compare_and_set(&initial.revision, 10),
        Err(ResourceError::Persistence)
    );
    assert_eq!(fixture.stored(), (0, 0));
    assert!(matches!(
        next(&mut subscription),
        ResourceEvent::Unavailable(ResourceError::Persistence)
    ));
    assert_eq!(resource.read().unwrap().value, 0);
    assert!(matches!(
        next(&mut subscription),
        ResourceEvent::Confirmed(_)
    ));
}

#[test]
fn resultado_desconocido_se_reconcilia_sin_repetir_la_escritura_confirmada() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let (initial, mut subscription) = resource.subscribe().unwrap();
    fixture.fault.store(2, Ordering::SeqCst);
    assert_eq!(
        resource.compare_and_set(&initial.revision, 10),
        Err(ResourceError::ResultUnknown)
    );
    assert_eq!(fixture.stored(), (1, 10));
    assert!(matches!(
        next(&mut subscription),
        ResourceEvent::Unavailable(ResourceError::ResultUnknown)
    ));
    assert_eq!(resource.read().unwrap().value, 10);
    assert!(matches!(
        resource.compare_and_set(&initial.revision, 20).unwrap(),
        ChangeResult::Conflict(_)
    ));
    assert_eq!(fixture.stored(), (1, 10));
}

#[test]
fn una_lectura_fallida_notifica_indisponibilidad_y_puede_reconciliarse() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let (_, mut subscription) = resource.subscribe().unwrap();
    fixture.fault.store(3, Ordering::SeqCst);
    assert_eq!(resource.read(), Err(ResourceError::Unavailable));
    assert!(matches!(
        next(&mut subscription),
        ResourceEvent::Unavailable(ResourceError::Unavailable)
    ));
    resource.read().unwrap();
    assert!(matches!(
        next(&mut subscription),
        ResourceEvent::Confirmed(_)
    ));
}

#[test]
fn reabrir_la_base_persistida_cambia_la_epoca_y_rechaza_revisiones_del_proceso_anterior() {
    let fixture = Fixture::new();
    let old = fixture.resource();
    let old_revision = old.read().unwrap().revision.clone();
    drop(old);
    let reopened = OwnedResource::new(key(), fixture.owner()).unwrap();
    assert_eq!(reopened.read().unwrap().value, 0);
    assert_ne!(reopened.read().unwrap().revision.epoch, old_revision.epoch);
    assert!(matches!(
        reopened.compare_and_set(&old_revision, 10).unwrap(),
        ChangeResult::Conflict(_)
    ));
    assert_eq!(fixture.stored(), (0, 0));
}

#[test]
fn una_restauracion_explicita_publica_epoca_nueva_aunque_reaparezca_el_estado_antiguo() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let (initial, mut subscription) = resource.subscribe().unwrap();
    resource.compare_and_set(&initial.revision, 10).unwrap();
    fixture.external_write(0, 0);
    let restored = resource.reinitialize(fixture.owner()).unwrap();
    assert_eq!(restored.value, initial.value);
    assert_ne!(restored.revision.epoch, initial.revision.epoch);
    assert!(matches!(
        resource.compare_and_set(&initial.revision, 20).unwrap(),
        ChangeResult::Conflict(_)
    ));
    let ResourceEvent::Confirmed(observed) = next(&mut subscription) else {
        panic!("restauración esperada");
    };
    assert_eq!(observed.revision, restored.revision);
}

#[test]
fn un_propietario_que_no_incrementa_la_revision_queda_bloqueado_hasta_reinicializar() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let (initial, mut subscription) = resource.subscribe().unwrap();
    fixture.fault.store(4, Ordering::SeqCst);
    assert_eq!(
        resource.compare_and_set(&initial.revision, 10),
        Err(ResourceError::OwnerContractViolation)
    );
    assert_eq!(resource.read(), Err(ResourceError::OwnerContractViolation));
    assert!(matches!(
        next(&mut subscription),
        ResourceEvent::Unavailable(ResourceError::OwnerContractViolation)
    ));
    let recovered = resource.reinitialize(fixture.owner()).unwrap();
    assert_ne!(recovered.revision.epoch, initial.revision.epoch);
}

#[test]
fn un_cambio_externo_sin_revision_o_una_secuencia_regresiva_se_rechazan() {
    for sequence in [0, 1] {
        let fixture = Fixture::new();
        let resource = fixture.resource();
        let initial = resource.read().unwrap();
        resource.compare_and_set(&initial.revision, 10).unwrap();
        fixture.external_write(sequence, 20);
        assert_eq!(resource.read(), Err(ResourceError::OwnerContractViolation));
    }
}

#[test]
fn la_secuencia_no_desborda_el_rango_interoperable() {
    let fixture = Fixture::new();
    fixture.external_write(MAX_REQUEST_ID, 0);
    let resource = fixture.resource();
    let initial = resource.read().unwrap();
    assert_eq!(
        resource.compare_and_set(&initial.revision, 10),
        Err(ResourceError::RevisionExhausted)
    );
    assert_eq!(fixture.stored(), (MAX_REQUEST_ID, 0));
}

#[test]
fn desaparecer_el_propietario_termina_la_espera_de_suscriptores() {
    let fixture = Fixture::new();
    let resource = fixture.resource();
    let (_, mut subscription) = resource.subscribe().unwrap();
    drop(resource);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    assert_eq!(
        runtime.block_on(async { subscription.next().await.err() }),
        Some(ResourceError::Unavailable)
    );
}
