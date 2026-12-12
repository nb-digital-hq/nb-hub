//! Ensayos aislados de nb-capability; las respuestas de fixtures no se anuncian como capacidades reales.

#![cfg(all(feature = "local", any(unix, windows)))]
#![allow(dead_code)] // El soporte SQLite se comparte con pruebas de fallos y carreras.
mod support;

use nb_capability::port::{Bootstrap, Client, Control, Reply, serve};
use nb_protocol::{capability::ChangeResult, frame::write_frame, local};
use std::time::Duration;
use tokio::time::{sleep, timeout};

#[tokio::test]
async fn un_enlace_autorizado_comparte_commit_conflictos_y_notificaciones_con_el_propietario() {
    let fixture = support::Fixture::new();
    let resource = fixture.resource();
    let session = local::new_session().unwrap();
    let credential = local::new_credential().unwrap();
    let (mut parent, supervisor) = tokio::io::duplex(4096);
    write_frame(
        &mut parent,
        &Bootstrap {
            session: session.clone(),
            credential: credential.clone(),
        },
    )
    .await
    .unwrap();
    let task = tokio::spawn(serve(resource.clone(), supervisor));
    let (mut client, initial) = timeout(Duration::from_secs(3), async {
        loop {
            if let Ok(connection) =
                Client::connect(&session, credential.clone(), std::process::id()).await
            {
                break connection;
            }
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    assert!(
        Client::connect(
            &session,
            local::new_credential().unwrap(),
            std::process::id()
        )
        .await
        .is_err()
    );
    assert!(
        Client::connect(
            &session,
            credential.clone(),
            std::process::id().wrapping_add(1)
        )
        .await
        .is_err()
    );
    let (mut observer, _) = Client::connect(&session, credential, std::process::id())
        .await
        .unwrap();
    let watching =
        tokio::spawn(async move { observer.observe(initial.revision, 2000).await.unwrap() });
    let revision = resource.read().unwrap().revision.clone();
    let Reply::Change(ChangeResult::Applied(changed)) =
        client.change(revision.clone(), 10.into()).await.unwrap()
    else {
        panic!("commit esperado")
    };
    assert_eq!(fixture.stored(), (1, 10));
    assert_eq!(resource.read().unwrap().revision, changed.revision);
    assert!(matches!(watching.await.unwrap(), Reply::Snapshot(s) if s == changed));
    assert!(
        matches!(client.change(revision, 20.into()).await.unwrap(), Reply::Change(ChangeResult::Conflict(s)) if s == changed)
    );
    assert!(matches!(
        client.observe(changed.revision, 1).await.unwrap(),
        Reply::NoChange
    ));
    drop(parent);
    timeout(Duration::from_secs(2), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(client.read().await.is_err());
    assert_eq!(resource.read().unwrap().value, 10);
    assert!(local::endpoint_is_closed(&local::path_for(&session).unwrap()).unwrap());
}

#[tokio::test]
async fn una_respuesta_equivocada_o_cancelada_no_puede_confirmar_otra_solicitud() {
    use nb_protocol::frame::read_frame;
    use serde_json::{Value, json};
    for cancelled in [false, true] {
        let fixture = support::Fixture::new();
        let initial = fixture.resource().read().unwrap();
        let session = local::new_session().unwrap();
        let credential = local::new_credential().unwrap();
        let endpoint = local::Endpoint::bind_named(&session).unwrap();
        let server = tokio::spawn(async move {
            let mut stream = endpoint.accept().await.unwrap();
            let _: Value = read_frame(&mut stream).await.unwrap().unwrap();
            write_frame(
                &mut stream,
                &json!({"id":1,"status":"snapshot","data":initial.as_ref()}),
            )
            .await
            .unwrap();
            let _: Value = read_frame(&mut stream).await.unwrap().unwrap();
            if cancelled {
                sleep(Duration::from_millis(30)).await;
            }
            // `closed` no es la respuesta válida a `read` aunque tenga el ID correcto.
            let _ = write_frame(&mut stream, &json!({"id":2,"status":"closed"})).await;
            local::finish_session(&mut stream).await;
        });
        let (mut client, _) = Client::connect(&session, credential, std::process::id())
            .await
            .unwrap();
        if cancelled {
            assert!(
                timeout(Duration::from_millis(5), client.read())
                    .await
                    .is_err()
            );
        } else {
            assert!(client.read().await.is_err());
        }
        assert!(client.read().await.is_err());
        server.await.unwrap();
    }
}

#[tokio::test]
async fn negociar_renovacion_conserva_el_recurso_y_solo_el_supervisor_la_envia() {
    let fixture = support::Fixture::new();
    let resource = fixture.resource();
    let session = local::new_session().unwrap();
    let credential = local::new_credential().unwrap();
    let (mut parent, supervisor) = tokio::io::duplex(4096);
    write_frame(
        &mut parent,
        &Bootstrap {
            session: session.clone(),
            credential: credential.clone(),
        },
    )
    .await
    .unwrap();
    let task = tokio::spawn(serve(resource.clone(), supervisor));
    let (mut client, initial, renewable) = timeout(Duration::from_secs(3), async {
        loop {
            if let Ok(connection) =
                Client::connect_with_renewal(&session, credential.clone(), std::process::id()).await
            {
                break connection;
            }
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    assert!(renewable);
    write_frame(&mut parent, &Control::Renew).await.unwrap();
    assert!(matches!(client.read().await.unwrap(), Reply::Snapshot(s) if s == initial));
    assert_eq!(fixture.stored(), (0, 0));
    drop(parent);
    timeout(Duration::from_secs(2), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(client.read().await.is_err());
    assert_eq!(resource.read().unwrap().value, 0);
}

#[tokio::test]
async fn propietario_anterior_negocia_v1_sin_enviar_control_desconocido() {
    use nb_protocol::frame::read_frame;
    use serde_json::{Value, json};
    let fixture = support::Fixture::new();
    let initial = fixture.resource().read().unwrap();
    let session = local::new_session().unwrap();
    let credential = local::new_credential().unwrap();
    let endpoint = local::Endpoint::bind_named(&session).unwrap();
    let server = tokio::spawn(async move {
        for version in [2, 1] {
            let mut stream = endpoint.accept().await.unwrap();
            let request: Value = read_frame(&mut stream).await.unwrap().unwrap();
            assert_eq!(request["params"]["version"], version);
            let response = if version == 2 {
                json!({"id":1,"status":"denied"})
            } else {
                json!({"id":1,"status":"snapshot","data":initial.as_ref()})
            };
            write_frame(&mut stream, &response).await.unwrap();
            if version == 2 {
                local::finish_session(&mut stream).await;
            }
        }
    });
    let (_, _, renewable) = Client::connect_with_renewal(&session, credential, std::process::id())
        .await
        .unwrap();
    assert!(!renewable);
    server.await.unwrap();
}
