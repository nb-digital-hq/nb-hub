//! Ensayos aislados de nb-service; las respuestas de fixtures no se anuncian como capacidades reales.

mod support;
use nb_protocol::{
    Operation, ResultData,
    attachment::PrivatePath,
    host::{AdminOperation, AdminOutcome, Permission},
    infrastructure::{Command, EstimateInput, Reply, Secret, Service},
};
use support::Host;
use zeroize::Zeroizing;
fn secret(s: &str) -> Secret {
    Secret(Zeroizing::new(s.into()))
}
async fn command(h: &mut Host, c: Command) -> Reply {
    match h.call(AdminOperation::Infrastructure { command: c }).await {
        AdminOutcome::Infrastructure(Reply::BackupStarted { id }) => {
            for _ in 0..500 {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                let backup = match h
                    .call(AdminOperation::Infrastructure {
                        command: Command::Status,
                    })
                    .await
                {
                    AdminOutcome::Infrastructure(Reply::State { backup, .. }) => backup,
                    _ => continue,
                };
                if let Some(j) = backup.job
                    && j.id == id
                {
                    if let Some(manifest) = j.manifest {
                        return Reply::Backup { manifest };
                    }
                    if let Some(code) = j.error {
                        return Reply::Error { code };
                    }
                }
            }
            panic!("BACKUP_JOB_TIMEOUT")
        }
        AdminOutcome::Infrastructure(r) => r,
        _ => panic!("INFRA_PROTOCOL_ERROR"),
    }
}
#[tokio::test]
async fn host_real_backup_puertos_permiso_granular_y_persistencia() {
    let root = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let mut host = Host::start().await;
    assert!(matches!(
        host.call(AdminOperation::ConfigureInfrastructure {
            directory: PrivatePath::new(root.path().to_owned())
        })
        .await,
        AdminOutcome::InfrastructureConfigured
    ));
    let phrase = match command(&mut host, Command::BackupGenerate { words: 12 }).await {
        Reply::Seed { phrase, .. } => phrase,
        _ => panic!("SEED_GENERATION_FAILED"),
    };
    assert!(matches!(
        command(
            &mut host,
            Command::BackupConfirm {
                phrase: secret("invalid"),
                store: false
            }
        )
        .await,
        Reply::Error { .. }
    ));
    assert!(matches!(
        command(
            &mut host,
            Command::BackupConfirm {
                phrase,
                store: false
            }
        )
        .await,
        Reply::Key { .. }
    ));
    let source = root.path().join("export.bin");
    let backup = root.path().join("export.nbbackup");
    let restored = root.path().join("restored.bin");
    std::fs::write(&source, b"only an explicit user export").unwrap();
    assert!(matches!(
        command(
            &mut host,
            Command::BackupCreate {
                source: PrivatePath::new(source.clone()),
                destination: PrivatePath::new(backup.clone()),
                app: "nb.hub".into()
            }
        )
        .await,
        Reply::Backup { .. }
    ));
    assert!(matches!(
        command(
            &mut host,
            Command::BackupVerify {
                source: PrivatePath::new(backup.clone())
            }
        )
        .await,
        Reply::Backup { .. }
    ));
    assert!(matches!(
        command(
            &mut host,
            Command::BackupRestore {
                source: PrivatePath::new(backup),
                destination: PrivatePath::new(restored.clone())
            }
        )
        .await,
        Reply::Backup { .. }
    ));
    assert_eq!(
        std::fs::read(source).unwrap(),
        std::fs::read(restored).unwrap()
    );
    let input = EstimateInput {
        app: "nb.books".into(),
        service: Service::Cloud,
        bytes: 1000,
        local_free_bytes: 0,
    };
    let e = match command(
        &mut host,
        Command::Estimate {
            input: input.clone(),
        },
    )
    .await
    {
        Reply::Estimate { estimate } => estimate,
        _ => panic!("ESTIMATE_FAILED"),
    };
    assert!(matches!(
        command(
            &mut host,
            Command::Enqueue {
                input: input.clone(),
                estimate_id: "wrong".into(),
                consent: true
            }
        )
        .await,
        Reply::Error { .. }
    ));
    assert!(matches!(
        command(
            &mut host,
            Command::Enqueue {
                input: input.clone(),
                estimate_id: e.id,
                consent: true
            }
        )
        .await,
        Reply::Ack
    ));
    let (_, credential) = host
        .grant(vec![
            Permission::EstimateInfrastructure {
                app: "nb.books".into(),
            },
            Permission::ResolveModel {
                model_id: "declared-model".into(),
            },
        ])
        .await;
    let mut client =
        nb_service::host::connect(&host.endpoint, credential, host.child.id().unwrap())
            .await
            .unwrap();
    assert!(matches!(
        client
            .call(Operation::EstimateInfrastructure { input })
            .await
            .unwrap(),
        ResultData::InfrastructureEstimate(_)
    ));
    assert!(matches!(
        client
            .call(Operation::ResolveModel {
                model_id: "declared-model".into()
            })
            .await
            .unwrap(),
        ResultData::InfrastructureUnavailable
    ));
    assert!(
        client
            .call(Operation::ResolveModel {
                model_id: "not-authorized".into()
            })
            .await
            .is_err()
    );
    assert!(
        matches!(command(&mut host,Command::Execute{id:"not-a-remote-job".into()}).await,Reply::Error{code} if code=="PORT_REMOTE_NOT_CONFIGURED")
    );
    assert_eq!(
        format!(
            "{:?}",
            Command::BackupImport {
                phrase: secret("private")
            }
        ),
        "InfrastructureCommand([REDACTED])"
    );
    host.stop().await;
    let mut host = Host::start().await;
    assert!(matches!(
        host.call(AdminOperation::ConfigureInfrastructure {
            directory: PrivatePath::new(root.path().to_owned())
        })
        .await,
        AdminOutcome::InfrastructureConfigured
    ));
    let id = match command(&mut host, Command::Status).await {
        Reply::State { ports, backup, .. } => {
            assert_eq!(ports.jobs.len(), 1);
            assert!(!ports.remote_configured);
            assert!(!backup.ready);
            ports.jobs[0].id.clone()
        }
        _ => panic!("STATUS_FAILED"),
    };
    assert!(matches!(
        command(&mut host, Command::Dequeue { id }).await,
        Reply::Ack
    ));
    host.stop().await;
}

#[tokio::test]
async fn respaldo_en_worker_no_bloquea_ping_y_se_cancela_al_salir() {
    let root = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let mut host = Host::start().await;
    assert!(matches!(
        host.call(AdminOperation::ConfigureInfrastructure {
            directory: PrivatePath::new(root.path().to_owned())
        })
        .await,
        AdminOutcome::InfrastructureConfigured
    ));
    let phrase = match command(&mut host, Command::BackupGenerate { words: 24 }).await {
        Reply::Seed { phrase, .. } => phrase,
        _ => panic!("SEED_FAILED"),
    };
    command(
        &mut host,
        Command::BackupConfirm {
            phrase,
            store: false,
        },
    )
    .await;
    let source = root.path().join("large.export");
    let dest = root.path().join("cancelled.nbbackup");
    std::fs::File::create(&source)
        .unwrap()
        .set_len(128 * 1024 * 1024)
        .unwrap();
    let (_, credential) = host.grant(vec![Permission::Ping]).await;
    let mut client =
        nb_service::host::connect(&host.endpoint, credential, host.child.id().unwrap())
            .await
            .unwrap();
    assert!(matches!(
        host.call(AdminOperation::Infrastructure {
            command: Command::BackupCreate {
                source: PrivatePath::new(source),
                destination: PrivatePath::new(dest.clone()),
                app: "nb.hub".into()
            }
        })
        .await,
        AdminOutcome::Infrastructure(Reply::BackupStarted { .. })
    ));
    assert_eq!(
        tokio::time::timeout(
            std::time::Duration::from_secs(2),
            client.call(Operation::Ping)
        )
        .await
        .unwrap()
        .unwrap(),
        ResultData::Pong
    );
    host.stop().await;
    assert!(!dest.exists());
}

#[tokio::test]
async fn referencia_real_verificada_solo_para_el_consumidor_autorizado() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use blake2::{Blake2b512, Digest};
    use ed25519_dalek::{Signer, SigningKey};
    use std::io::{Read, Write};
    let content = b"shared model fixture for a real authorized IPC consumer";
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut header = Vec::new();
        loop {
            let mut b = [0];
            stream.read_exact(&mut b).unwrap();
            header.push(b[0]);
            if header.ends_with(b"\r\n\r\n") {
                break;
            }
        }
        stream
            .write_all(
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    content.len()
                )
                .as_bytes(),
            )
            .unwrap();
        stream.write_all(content).unwrap();
    });
    let signing = SigningKey::from_bytes(&[53; 32]);
    let mut public = b"Ed".to_vec();
    public.extend([1u8; 8]);
    public.extend(signing.verifying_key().as_bytes());
    let sig = signing.sign(&Blake2b512::digest(content)).to_bytes();
    let comment = "timestamp:1\tfile:fixture";
    let global = signing.sign(&[sig.as_slice(), comment.as_bytes()].concat());
    let mut packet = b"ED".to_vec();
    packet.extend([1u8; 8]);
    packet.extend(sig);
    let public_key = STANDARD.encode(format!(
        "untrusted comment: test\n{}\n",
        STANDARD.encode(public)
    ));
    let signature = STANDARD.encode(format!(
        "untrusted comment: test\n{}\ntrusted comment: {comment}\n{}\n",
        STANDARD.encode(packet),
        STANDARD.encode(global.to_bytes())
    ));
    let hash = format!("{:x}", sha2::Sha256::digest(content));
    let body=serde_json::json!({"schema":1,"revision":1,"models":[{"id":"ipc-fixture-v1","version":"1.0.0","name":"IPC test fixture","runtime":"test","bytes":content.len(),"sha256":hash,"url":format!("http://{address}/model"),"signature":signature,"public_key":public_key,"required_by":["nb.hub"],"license":"CC0-1.0 (test fixture)"}]}).to_string();
    let signature = STANDARD.encode(signing.sign(body.as_bytes()).to_bytes());
    let publisher = STANDARD.encode(signing.verifying_key().as_bytes());
    let root = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let mut host = Host::start().await;
    assert!(matches!(
        host.call(AdminOperation::ConfigureInfrastructure {
            directory: PrivatePath::new(root.path().to_owned())
        })
        .await,
        AdminOutcome::InfrastructureConfigured
    ));
    assert!(matches!(
        command(
            &mut host,
            Command::ModelsImport {
                body,
                signature,
                publisher,
                consent: true
            }
        )
        .await,
        Reply::Ack
    ));
    assert!(matches!(
        command(
            &mut host,
            Command::ModelsPrepare {
                id: "ipc-fixture-v1".into(),
                development_loopback: true
            }
        )
        .await,
        Reply::Ack
    ));
    let mut ready = false;
    for _ in 0..500 {
        if let Reply::State { models, .. } = command(&mut host, Command::Status).await
            && models.models[0].state == "ready"
        {
            ready = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert!(ready);
    server.join().unwrap();
    let (_, credential) = host
        .grant(vec![Permission::ResolveModel {
            model_id: "ipc-fixture-v1".into(),
        }])
        .await;
    let mut client =
        nb_service::host::connect(&host.endpoint, credential, host.child.id().unwrap())
            .await
            .unwrap();
    let reference = match client
        .call(Operation::ResolveModel {
            model_id: "ipc-fixture-v1".into(),
        })
        .await
        .unwrap()
    {
        ResultData::ModelReference(r) => r,
        _ => panic!("MODEL_REFERENCE_MISSING"),
    };
    assert_eq!(format!("{reference:?}"), "ModelReference([REDACTED])");
    assert_eq!(reference.bytes, content.len() as u64);
    assert_eq!(reference.sha256, hash);
    assert_eq!(std::fs::read(reference.path).unwrap(), content);
    assert_eq!(reference.lease_seconds, 60);
    let (_, restricted) = host.grant(vec![Permission::Ping]).await;
    let mut other = nb_service::host::connect(&host.endpoint, restricted, host.child.id().unwrap())
        .await
        .unwrap();
    assert!(
        other
            .call(Operation::ResolveModel {
                model_id: "ipc-fixture-v1".into()
            })
            .await
            .is_err()
    );
    assert!(
        matches!(command(&mut host,Command::ModelsRemove{id:"ipc-fixture-v1".into()}).await,Reply::Error{code} if code=="MODEL_BUSY")
    );
    host.stop().await;
}
