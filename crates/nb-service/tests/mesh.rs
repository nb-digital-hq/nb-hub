//! Nodos reales en procesos separados. Ninguna app propietaria ni proveedor ficticio.
mod support;
use nb_protocol::{
    ErrorCode, Operation, ResultData,
    attachment::PrivatePath,
    client::ClientError,
    host::{AdminOperation, AdminOutcome, Permission},
    mesh::{MeshCommand as C, MeshReply as R, MeshStatus, Scope},
};
use std::time::Duration;
use support::Host;
use tokio::time::{sleep, timeout};
struct Node {
    host: Host,
    root: tempfile::TempDir,
}
impl Node {
    async fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let mut host = Host::start().await;
        assert!(matches!(
            host.call(AdminOperation::ConfigureMesh {
                directory: PrivatePath::new(root.path().to_owned())
            })
            .await,
            AdminOutcome::MeshConfigured
        ));
        let mut n = Self { host, root };
        n.start(0).await;
        n
    }
    async fn cmd(&mut self, c: C) -> R {
        match self.host.call(AdminOperation::Mesh { command: c }).await {
            AdminOutcome::Mesh(r) => r,
            r => panic!("unexpected control outcome {r:?}"),
        }
    }
    async fn start(&mut self, port: u16) -> MeshStatus {
        match self
            .cmd(C::Start {
                listen_ip: "127.0.0.1".into(),
                port,
                label: "Nodo de prueba aislado".into(),
                discovery: false,
                ephemeral: true,
            })
            .await
        {
            R::Status(s) => s,
            R::Error { code } => panic!("mesh start failed: {code}"),
            _ => panic!("mesh start failed"),
        }
    }
    async fn status(&mut self) -> MeshStatus {
        match self.cmd(C::Status).await {
            R::Status(s) => s,
            _ => panic!("status failed"),
        }
    }
    async fn until(&mut self, f: impl Fn(&MeshStatus) -> bool) -> MeshStatus {
        timeout(Duration::from_secs(8), async {
            loop {
                let s = self.status().await;
                if f(&s) {
                    break s;
                }
                sleep(Duration::from_millis(25)).await;
            }
        })
        .await
        .expect("real mesh condition timed out")
    }
    async fn invitation(&mut self, ttl: u16) -> String {
        match self.cmd(C::CreateInvitation { ttl_seconds: ttl }).await {
            R::Invitation { uri, qr_svg, .. } => {
                assert!(qr_svg.starts_with("<svg"));
                assert!(qr_svg.contains("#000"));
                uri
            }
            _ => panic!("invitation failed"),
        }
    }
    async fn stop(self) {
        self.host.stop().await;
    }
}
async fn pair(a: &mut Node, b: &mut Node) -> (String, String, String) {
    let uri = a.invitation(120).await;
    assert!(matches!(b.cmd(C::Join { uri: uri.clone() }).await, R::Ack));
    let pa = a.until(|s| !s.pending.is_empty()).await.pending.remove(0);
    let pb = b.until(|s| !s.pending.is_empty()).await.pending.remove(0);
    assert_eq!(pa.code, pb.code);
    for (n, p) in [(&mut *a, pa), (&mut *b, pb)] {
        assert!(matches!(
            n.cmd(C::Confirm {
                pair_id: p.id,
                code: p.code,
                accept: true,
                scopes: vec![Scope::presence()]
            })
            .await,
            R::Ack
        ));
    }
    let aid = a
        .until(|s| s.peers.iter().any(|p| p.online))
        .await
        .identity
        .unwrap();
    let bid = b
        .until(|s| s.peers.iter().any(|p| p.online))
        .await
        .identity
        .unwrap();
    (aid, bid, uri)
}
#[tokio::test]
async fn dos_procesos_tls_pareo_clientes_aislados_reconexion_y_revocacion() {
    let mut a = Node::new().await;
    let mut b = Node::new().await;
    let (aid, bid, consumed) = pair(&mut a, &mut b).await;
    // Dos sesiones locales independientes reutilizan confianza, no claves privadas Mesh.
    let (_, ca) = a
        .host
        .grant(vec![Permission::MeshPresence {
            peer_id: bid.clone(),
        }])
        .await;
    let cb = match a
        .host
        .call(AdminOperation::Grant {
            principal: "nb.mesh.test.client-b".into(),
            permissions: vec![Permission::MeshPresence {
                peer_id: bid.clone(),
            }],
        })
        .await
    {
        AdminOutcome::Granted { credential, .. } => credential,
        _ => panic!("second isolated client grant failed"),
    };
    assert!(ca.expose_secret() != cb.expose_secret());
    let pid = a.host.child.id().unwrap();
    let mut first = nb_service::host::connect(&a.host.endpoint, ca, pid)
        .await
        .unwrap();
    let mut second = nb_service::host::connect(&a.host.endpoint, cb, pid)
        .await
        .unwrap();
    for client in [&mut first, &mut second] {
        assert!(
            matches!(client.call(Operation::MeshPresence{peer_id:bid.clone()}).await.unwrap(),ResultData::MeshPresence(p) if p.id==bid&&p.online)
        );
    }
    assert!(matches!(
        second
            .call(Operation::MeshPresence {
                peer_id: aid.clone()
            })
            .await,
        Err(ClientError::Remote(ErrorCode::PermissionDenied))
    ));
    // Un par conectado no abre otro intento. El consumo también se comprueba
    // después del rechazo, sin un registro de confianza previo.
    assert!(
        matches!(b.cmd(C::Join { uri: consumed }).await, R::Error{code} if code=="MESH_ALREADY_CONNECTED")
    );
    assert!(a.status().await.pending.is_empty());
    // Caída del transporte real y listener; identidad en memoria de la misma sesión.
    let before = b.status().await;
    let port: std::net::SocketAddr = before.listen_address.unwrap().parse().unwrap();
    assert!(matches!(b.cmd(C::Stop).await, R::Ack));
    a.until(|s| s.peers.iter().all(|p| !p.online)).await;
    let restarted = b.start(port.port()).await;
    assert_eq!(restarted.identity.as_deref(), Some(bid.as_str()));
    assert!(matches!(
        a.cmd(C::Reconnect {
            peer_id: bid.clone(),
            address: None
        })
        .await,
        R::Ack
    ));
    a.until(|s| s.peers.iter().any(|p| p.online)).await;
    b.until(|s| s.peers.iter().any(|p| p.online)).await;
    assert!(matches!(
        a.cmd(C::Revoke {
            peer_id: bid.clone()
        })
        .await,
        R::Ack
    ));
    b.until(|s| s.peers.iter().all(|p| !p.online)).await;
    assert!(matches!(
        first
            .call(Operation::MeshPresence {
                peer_id: bid.clone()
            })
            .await
            .unwrap(),
        ResultData::MeshUnavailable
    ));
    // Persistencia real del registro; reiniciar la red no restaura el dispositivo.
    let aport: std::net::SocketAddr = a.status().await.listen_address.unwrap().parse().unwrap();
    a.cmd(C::Stop).await;
    a.start(aport.port()).await;
    assert!(a.status().await.peers[0].revoked);
    assert!(matches!(
        b.cmd(C::Reconnect {
            peer_id: aid,
            address: None
        })
        .await,
        R::Ack
    ));
    let denied = b
        .until(|s| s.notice.as_deref() == Some("MESH_REVOKED"))
        .await;
    assert!(!denied.peers[0].online);
    assert!(
        matches!(a.cmd(C::Reconnect {peer_id:bid, address:None}).await,R::Error{code} if code=="MESH_REVOKED")
    );
    a.stop().await;
    b.stop().await;
}
#[tokio::test]
async fn invitacion_expirada_rechazo_explicito_y_ambito_inexistente() {
    let mut a = Node::new().await;
    let mut b = Node::new().await;
    let uri = a.invitation(1).await;
    sleep(Duration::from_millis(1200)).await;
    assert!(matches!(b.cmd(C::Join{uri}).await,R::Error{code} if code=="MESH_INVITATION_EXPIRED"));
    let uri = a.invitation(120).await;
    b.cmd(C::Join { uri: uri.clone() }).await;
    let p = a.until(|s| !s.pending.is_empty()).await.pending.remove(0);
    assert!(
        matches!(a.cmd(C::Confirm{pair_id:p.id.clone(),code:p.code.clone(),accept:true,scopes:vec![Scope{app:"nb.books".into(),capability:"invented".into()}]}).await,R::Error{code} if code=="MESH_SCOPE_UNAVAILABLE")
    );
    assert!(matches!(
        a.cmd(C::Confirm {
            pair_id: p.id,
            code: p.code,
            accept: false,
            scopes: vec![]
        })
        .await,
        R::Ack
    ));
    b.until(|s| s.notice.as_deref() == Some("MESH_REJECTED"))
        .await;
    assert!(matches!(b.cmd(C::Join { uri }).await, R::Ack));
    b.until(|s| s.notice.as_deref() == Some("MESH_INVITATION_INVALID"))
        .await;
    assert!(a.status().await.peers.is_empty());
    assert!(b.status().await.peers.is_empty());
    a.stop().await;
    b.stop().await;
}
#[tokio::test]
async fn clave_distinta_en_la_misma_direccion_y_resume_desconocido_se_rechazan() {
    let mut a = Node::new().await;
    let mut b = Node::new().await;
    let (aid, bid, _) = pair(&mut a, &mut b).await;
    let baddr = b.status().await.listen_address.unwrap();
    let port: std::net::SocketAddr = baddr.parse().unwrap();
    b.cmd(C::Stop).await;
    a.until(|s| s.peers.iter().all(|p| !p.online)).await;
    let mut stranger = Node::new().await;
    stranger.cmd(C::Stop).await;
    let sid = stranger.start(port.port()).await.identity.unwrap();
    assert_ne!(sid, bid);
    a.cmd(C::Reconnect {
        peer_id: bid.clone(),
        address: None,
    })
    .await;
    a.until(|s| {
        s.peers
            .iter()
            .any(|p| p.error.as_deref() == Some("MESH_IDENTITY_CHANGED"))
    })
    .await;
    assert!(!a.status().await.peers[0].online);
    // Un iniciador malicioso puede fabricar su confianza local pública; el receptor
    // no debe confundirla con autorización propia. Ninguna clave privada se copia.
    let aaddr = a.status().await.listen_address.unwrap();
    stranger.cmd(C::Stop).await;
    let file = stranger.root.path().join("mesh.json");
    let mut value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    value["peers"] = serde_json::json!([{"id":aid,"label":"Objetivo de prueba","address":aaddr,"scopes":[{"app":"nb.hub","capability":"mesh.presence"}],"revoked":false,"online":false,"lastActivity":null,"error":null}]);
    std::fs::write(file, serde_json::to_vec(&value).unwrap()).unwrap();
    stranger.start(0).await;
    stranger
        .cmd(C::Reconnect {
            peer_id: aid,
            address: None,
        })
        .await;
    stranger
        .until(|s| s.notice.as_deref() == Some("MESH_UNTRUSTED"))
        .await;
    assert_eq!(a.status().await.peers.len(), 1);
    assert_eq!(a.status().await.peers[0].id, bid);
    a.stop().await;
    b.stop().await;
    stranger.stop().await;
}
