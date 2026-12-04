pub mod qr;
pub mod server;
pub mod state;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;

use axum::serve::ListenerExt;
use tokio::net::{TcpListener, UdpSocket};

use crate::state::AppState;

pub const DISCOVERY_PORT: u16 = 5332;
pub const DISCOVERY_PROBE: &[u8] = b"SOFTDROP_DISCOVER_V1";

pub struct ServerConfig {
    pub bind_addr: SocketAddr,
    pub storage_dir: PathBuf,
    pub host_name: String,
    pub advertised_host: Option<String>,
}

pub struct RunningServer {
    pub local_addr: SocketAddr,
    pub lan_url: String,
    pub state: AppState,
    listener: TcpListener,
}

impl RunningServer {
    pub async fn bind(config: ServerConfig) -> Result<Self, std::io::Error> {
        tokio::fs::create_dir_all(&config.storage_dir).await?;
        let listener = TcpListener::bind(config.bind_addr).await?;
        let local_addr = listener.local_addr()?;

        let port = local_addr.port();
        let advertised = config.advertised_host.clone();
        let host = advertised
            .clone()
            .or_else(|| {
                state::detect_network_interfaces(port)
                    .into_iter()
                    .next()
                    .map(|i| i.ip)
            })
            .or_else(detect_lan_ip)
            .unwrap_or_else(|| "127.0.0.1".to_string());
        let lan_url = format!("http://{}:{}", host, port);
        let state = AppState::new(
            config.storage_dir,
            port,
            advertised,
            lan_url.clone(),
            config.host_name,
        );

        Ok(Self {
            local_addr,
            lan_url,
            state,
            listener,
        })
    }

    pub async fn serve_until_shutdown(self) -> Result<(), std::io::Error> {
        let discovery_state = self.state.clone();
        let discovery_port = self.local_addr.port();
        let discovery_task = tokio::spawn(async move {
            run_udp_discovery_responder(discovery_state, discovery_port).await;
        });

        let app = server::build_router(self.state);
        let listener = self.listener.tap_io(|tcp_stream| {
            let _ = tcp_stream.set_nodelay(true);
        });
        let res = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(shutdown_signal())
        .await;
        discovery_task.abort();
        res
    }
}

async fn run_udp_discovery_responder(state: AppState, http_port: u16) {
    let bind_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), DISCOVERY_PORT);
    let Ok(sock) = UdpSocket::bind(bind_addr).await else {
        return;
    };
    let mut buf = [0u8; 256];
    loop {
        match sock.recv_from(&mut buf).await {
            Ok((n, src)) => {
                if !state.is_discoverable() {
                    continue;
                }
                if n >= DISCOVERY_PROBE.len() && &buf[..DISCOVERY_PROBE.len()] == DISCOVERY_PROBE {
                    let display_name = state.discovery_display_name().await;
                    let reply = serde_json::json!({
                        "magic": "SOFTDROP_HOST_V1",
                        "host_name": display_name,
                        "port": http_port,
                    })
                    .to_string();
                    let _ = sock.send_to(reply.as_bytes(), src).await;
                }
            }
            Err(_) => {
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            }
        }
    }
}

pub fn detect_lan_ip() -> Option<String> {
    if let Ok(ip) = local_ip_address::local_ip() {
        if !ip.is_loopback() {
            return Some(ip.to_string());
        }
    }
    if let Ok(ifaces) = local_ip_address::list_afinet_netifas() {
        for (name, ip) in ifaces {
            if let std::net::IpAddr::V4(v4) = ip {
                if !v4.is_loopback()
                    && !v4.is_link_local()
                    && !name.starts_with("rmnet")
                    && !name.starts_with("ccmni")
                    && !name.starts_with("docker")
                {
                    return Some(v4.to_string());
                }
            }
        }
    }
    None
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
