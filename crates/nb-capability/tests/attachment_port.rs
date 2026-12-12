//! Ensayos aislados de nb-capability; las respuestas de fixtures no se anuncian como capacidades reales.

#![cfg(all(feature = "attachment", any(unix, windows)))]
#![allow(dead_code)]
mod support;

use nb_capability::{
    attachment::{
        Access, AttachmentError, ClientIdentity, Participants, PendingChallenge, SecretStore,
    },
    port::{Bootstrap, Client, Reply, Session},
};
use nb_protocol::local;
use std::time::Duration;
use tokio::{sync::watch, time::timeout};
use zeroize::Zeroizing;

struct Fixture;
impl SecretStore for Fixture {
    fn load(&self) -> Result<Option<Zeroizing<Vec<u8>>>, AttachmentError> {
        Ok(Some(Zeroizing::new(vec![7; 32])))
    }
    fn save(&self, _: &[u8]) -> Result<(), AttachmentError> {
        unreachable!()
    }
}

#[tokio::test]
async fn lectura_sola_no_escribe_y_revocar_cierra_clientes_y_puerto_sin_afectar_al_propietario() {
    for drop_sender in [false, true] {
        let fixture = support::Fixture::new();
        let resource = fixture.resource();
        let key = resource.read().unwrap().key.clone();
        let identity = ClientIdentity::open(&Fixture, false).unwrap();
        let participants = Participants::new(std::process::id(), std::process::id()).unwrap();
        let mut pending = PendingChallenge::new(
            key.clone(),
            identity.public(),
            Access::READ_ONLY,
            participants,
        )
        .unwrap();
        let verified = pending
            .consume(
                &identity
                    .prove(pending.challenge(), &key, Access::READ_ONLY, participants)
                    .unwrap(),
            )
            .unwrap();
        let session = local::new_session().unwrap();
        let credential = local::new_credential().unwrap();
        let (revocation, revoked) = watch::channel(false);
        let server = Session::bind_authorized(
            resource.clone(),
            Bootstrap {
                session: session.clone(),
                credential: credential.clone(),
            },
            &verified,
            revoked,
        )
        .unwrap();
        let (_control, supervisor) = tokio::io::duplex(4096);
        let task = tokio::spawn(server.serve(supervisor));
        let (mut writer, initial) =
            Client::connect(&session, credential.clone(), std::process::id())
                .await
                .unwrap();
        let (mut observer, _) = Client::connect(&session, credential.clone(), std::process::id())
            .await
            .unwrap();
        assert!(matches!(
            writer
                .change(initial.revision.clone(), 10.into())
                .await
                .unwrap(),
            Reply::Denied
        ));
        assert_eq!(fixture.stored(), (0, 0));
        let watching = tokio::spawn(async move { observer.observe(initial.revision, 5000).await });
        if drop_sender {
            drop(revocation);
        } else {
            revocation.send_replace(true);
        }
        timeout(Duration::from_secs(2), task)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(
            timeout(Duration::from_secs(2), watching)
                .await
                .unwrap()
                .unwrap()
                .is_err()
        );
        assert!(
            Client::connect(&session, credential, std::process::id())
                .await
                .is_err()
        );
        assert_eq!(resource.read().unwrap().value, 0);
    }
}

#[tokio::test]
async fn un_pid_distinto_no_usa_la_credencial_y_una_concesion_ya_revocada_no_abre_el_puerto() {
    for revoked_initially in [false, true] {
        let fixture = support::Fixture::new();
        let resource = fixture.resource();
        let key = resource.read().unwrap().key.clone();
        let identity = ClientIdentity::open(&Fixture, false).unwrap();
        let participants = Participants::new(std::process::id() + 1, std::process::id()).unwrap();
        let mut pending =
            PendingChallenge::new(key.clone(), identity.public(), Access::ALL, participants)
                .unwrap();
        let verified = pending
            .consume(
                &identity
                    .prove(pending.challenge(), &key, Access::ALL, participants)
                    .unwrap(),
            )
            .unwrap();
        let session = local::new_session().unwrap();
        let credential = local::new_credential().unwrap();
        let (_revocation, revoked) = watch::channel(revoked_initially);
        let server = Session::bind_authorized(
            resource,
            Bootstrap {
                session: session.clone(),
                credential: credential.clone(),
            },
            &verified,
            revoked,
        );
        if revoked_initially {
            assert!(server.is_err());
            continue;
        }
        let (control, supervisor) = tokio::io::duplex(4096);
        let task = tokio::spawn(server.unwrap().serve(supervisor));
        assert!(
            Client::connect(&session, credential, std::process::id())
                .await
                .is_err()
        );
        drop(control);
        task.await.unwrap().unwrap();
        assert_eq!(fixture.stored(), (0, 0));
    }
}
