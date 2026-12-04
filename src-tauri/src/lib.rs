use std::collections::hash_map::RandomState;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hasher};
use std::io::{Read, Seek, SeekFrom};
#[cfg(target_os = "android")]
use std::io::Write;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use axum::body::{Body as AxumBody, Bytes as AxumBytes};
use axum::extract::{Path as AxumPath, Query as AxumQuery, State as AxumState};
use axum::http::{HeaderMap as AxumHeaderMap, HeaderName as AxumHeaderName, HeaderValue as AxumHeaderValue, StatusCode as AxumStatusCode};
use axum::response::{IntoResponse, Response as AxumResponse};
use axum::routing::get;
use axum::Router as AxumRouter;
use futures_util::{SinkExt, StreamExt};
use reqwest::header::{CONTENT_LENGTH, COOKIE, RANGE, SET_COOKIE, USER_AGENT};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use softdrop::{RunningServer, ServerConfig};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FsExt, OpenOptions as FsOpenOptions};
#[cfg(not(target_os = "android"))]
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio::sync::{mpsc, Mutex, RwLock};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use url::Url;

const CHUNK_THRESHOLD: u64 = 1024 * 1024;
#[cfg(not(target_os = "android"))]
const PARALLEL_DL_THRESHOLD: u64 = 8 * 1024 * 1024;
const MAX_TEXT_PREVIEW_BYTES: usize = 200 * 1024;
const APP_VERSION: &str = "0.4.0";

#[derive(Clone)]
struct ConnectionTarget {
    base_url: String,
    cookie: String,
    is_host_mode: bool,
}

#[derive(Clone)]
struct ActiveUploadControl {
    cancelled: Arc<AtomicBool>,
    cancelled_by_host: Arc<AtomicBool>,
    server_upload_id: Arc<RwLock<Option<String>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TransferConfig {
    #[serde(default = "default_preset")]
    preset: String,
    #[serde(default)]
    upload_chunk_mb: u8,
    #[serde(default = "default_upload_parallel")]
    upload_parallel: u8,
    #[serde(default = "default_max_retries")]
    max_retries: u8,
    #[serde(default = "default_download_parallel")]
    download_parallel: u8,
}

fn default_preset() -> String {
    "auto".to_string()
}

fn default_upload_parallel() -> u8 {
    4
}

fn default_max_retries() -> u8 {
    6
}

fn default_download_parallel() -> u8 {
    1
}

impl Default for TransferConfig {
    fn default() -> Self {
        Self {
            preset: default_preset(),
            upload_chunk_mb: 0,
            upload_parallel: default_upload_parallel(),
            max_retries: default_max_retries(),
            download_parallel: default_download_parallel(),
        }
    }
}

impl TransferConfig {
    fn sanitize(mut self) -> Self {
        self.preset = match self.preset.as_str() {
            "auto" | "stable" | "fast" | "custom" => self.preset,
            _ => "auto".to_string(),
        };
        self.upload_chunk_mb = match self.upload_chunk_mb {
            0 | 1 | 2 | 4 | 8 => self.upload_chunk_mb,
            v if v > 8 => 8,
            _ => 2,
        };
        self.upload_parallel = self.upload_parallel.clamp(1, 6);
        self.max_retries = self.max_retries.clamp(3, 10);
        self.download_parallel = self.download_parallel.clamp(1, 3);
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppSettings {
    save_dir: Option<String>,
    #[serde(default)]
    ask_every_time: bool,
    #[serde(default)]
    transfer_config: TransferConfig,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            save_dir: None,
            ask_every_time: cfg!(target_os = "android"),
            transfer_config: TransferConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct StorageVolumeInfo {
    name: String,
    path: String,
    kind: String,
}

struct NativeState {
    local_port: Arc<OnceLock<u16>>,
    local_state: Arc<OnceLock<softdrop::state::AppState>>,
    media_proxy_port: Arc<OnceLock<u16>>,
    media_token: String,
    storage_dir: RwLock<PathBuf>,
    ask_every_time: AtomicBool,
    transfer_config: RwLock<TransferConfig>,
    settings_path: PathBuf,
    user_agent: String,
    platform: String,
    http: reqwest::Client,
    http_no_redirect: reqwest::Client,
    target: Arc<RwLock<Option<ConnectionTarget>>>,
    ws_task: Mutex<Option<JoinHandle<()>>>,
    uploads: Arc<Mutex<HashMap<String, ActiveUploadControl>>>,
    downloads: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

#[derive(Clone)]
struct MediaProxyState {
    token: String,
    http: reqwest::Client,
    user_agent: String,
    target: Arc<RwLock<Option<ConnectionTarget>>>,
}

#[derive(Serialize)]
struct MediaProxyInfo {
    base_url: String,
    token: String,
}

#[derive(Deserialize)]
struct MediaProxyQuery {
    t: Option<String>,
}

fn generate_local_token() -> String {
    let mut out = String::with_capacity(32);
    for i in 0..2u64 {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(softdrop::state::now_millis());
        h.write_u64(i);
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

async fn proxy_media_file(
    AxumState(proxy): AxumState<MediaProxyState>,
    AxumPath(file_id): AxumPath<String>,
    AxumQuery(query): AxumQuery<MediaProxyQuery>,
    headers: AxumHeaderMap,
) -> AxumResponse {
    if query.t.as_deref() != Some(proxy.token.as_str()) {
        return (AxumStatusCode::FORBIDDEN, "Forbidden").into_response();
    }

    let Some(target) = proxy.target.read().await.clone() else {
        return (AxumStatusCode::SERVICE_UNAVAILABLE, "Not connected").into_response();
    };

    let mut req = proxy
        .http
        .get(format!("{}/api/files/{file_id}?inline=1", target.base_url))
        .header(USER_AGENT, &proxy.user_agent)
        .header(COOKIE, &target.cookie);

    if let Some(range_val) = headers.get("range").and_then(|v| v.to_str().ok()) {
        req = req.header(RANGE, range_val);
    }

    let resp = match req.send().await {
        Ok(r) => r,
        Err(_) => return (AxumStatusCode::BAD_GATEWAY, "Upstream unreachable").into_response(),
    };

    let status = AxumStatusCode::from_u16(resp.status().as_u16())
        .unwrap_or(AxumStatusCode::INTERNAL_SERVER_ERROR);
    let upstream_headers = resp.headers().clone();
    let stream = resp.bytes_stream();
    let mut out = AxumResponse::new(AxumBody::from_stream(stream));
    *out.status_mut() = status;

    let out_headers = out.headers_mut();
    for name in [
        "content-type",
        "content-length",
        "content-range",
        "accept-ranges",
        "cache-control",
    ] {
        if let Some(val) = upstream_headers.get(name) {
            if let (Ok(hn), Ok(hv)) = (
                AxumHeaderName::from_bytes(name.as_bytes()),
                AxumHeaderValue::from_bytes(val.as_bytes()),
            ) {
                out_headers.insert(hn, hv);
            }
        }
    }
    out_headers.insert(
        AxumHeaderName::from_static("access-control-allow-origin"),
        AxumHeaderValue::from_static("*"),
    );
    out_headers.insert(
        AxumHeaderName::from_static("access-control-expose-headers"),
        AxumHeaderValue::from_static("Content-Length, Content-Range, Accept-Ranges"),
    );

    out
}

#[derive(Serialize)]
struct AppSettingsInfo {
    version: String,
    platform: String,
    storage_dir: String,
    ask_every_time: bool,
    transfer_config: TransferConfig,
    storage_volumes: Vec<StorageVolumeInfo>,
    local_port: u16,
    target_url: Option<String>,
    mode: String,
    can_pick_folder: bool,
    has_qr_scanner: bool,
}

#[derive(Clone, Serialize)]
struct NativeTransferProgress {
    id: String,
    direction: String,
    server_upload_id: Option<String>,
    name: String,
    loaded: u64,
    total: u64,
    speed_bps: u64,
    status: String,
    note: Option<String>,
}

#[derive(Serialize)]
struct NativeDownloadResult {
    path: String,
    size: u64,
    cancelled: bool,
}

#[derive(Serialize)]
struct NativePreviewResult {
    kind: String,
    mime: String,
    text: Option<String>,
    truncated: bool,
}

#[derive(Serialize, Clone)]
struct DiscoveredHost {
    host_name: String,
    ip: String,
    port: u16,
    url: String,
}

fn app_platform() -> &'static str {
    #[cfg(target_os = "android")]
    {
        "android"
    }
    #[cfg(target_os = "ios")]
    {
        "ios"
    }
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
    #[cfg(target_os = "macos")]
    {
        "macos"
    }
    #[cfg(all(
        not(target_os = "android"),
        not(target_os = "ios"),
        not(target_os = "windows"),
        not(target_os = "macos")
    ))]
    {
        "linux"
    }
}

fn app_user_agent() -> String {
    match app_platform() {
        "android" => "SoftDropApp/Android".to_string(),
        "ios" => "SoftDropApp/iOS".to_string(),
        "windows" => "SoftDropApp/Windows".to_string(),
        "macos" => "SoftDropApp/macOS".to_string(),
        _ => "SoftDropApp/Linux".to_string(),
    }
}

fn settings_file_path(app: &tauri::App) -> PathBuf {
    if let Ok(cfg) = app.path().app_config_dir() {
        let _ = std::fs::create_dir_all(&cfg);
        return cfg.join("settings.json");
    }
    std::env::temp_dir().join("softdrop-settings.json")
}

fn load_settings(settings_path: &PathBuf) -> AppSettings {
    std::fs::read_to_string(settings_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<AppSettings>(&raw).ok())
        .unwrap_or_default()
}

fn save_settings(
    settings_path: &PathBuf,
    dir: &PathBuf,
    ask_every_time: bool,
    transfer_config: &TransferConfig,
) {
    let settings = AppSettings {
        save_dir: Some(dir.to_string_lossy().to_string()),
        ask_every_time,
        transfer_config: transfer_config.clone(),
    };
    if let Ok(json) = serde_json::to_string_pretty(&settings) {
        let _ = std::fs::write(settings_path, json);
    }
}

fn resolve_default_storage_dir(app: &tauri::App) -> PathBuf {
    #[cfg(not(target_os = "android"))]
    {
        if let Ok(dl) = app.path().download_dir() {
            let dir = dl.join("SoftDrop");
            if std::fs::create_dir_all(&dir).is_ok() {
                return dir;
            }
        }
    }
    #[cfg(target_os = "android")]
    {
        let pub_dl = PathBuf::from("/storage/emulated/0/Download/SoftDrop");
        if std::fs::create_dir_all(&pub_dl).is_ok() {
            return pub_dl;
        }
    }
    if let Ok(data) = app.path().app_data_dir() {
        let dir = data.join("SoftDrop");
        let _ = std::fs::create_dir_all(&dir);
        return dir;
    }
    std::env::temp_dir().join("SoftDrop")
}

fn detect_storage_volumes(current_dir: &PathBuf) -> Vec<StorageVolumeInfo> {
    let mut volumes = Vec::new();

    #[cfg(target_os = "android")]
    {
        volumes.push(StorageVolumeInfo {
            name: "Internal Downloads".to_string(),
            path: "/storage/emulated/0/Download/SoftDrop".to_string(),
            kind: "internal".to_string(),
        });
        if let Ok(entries) = std::fs::read_dir("/storage") {
            for entry in entries.flatten() {
                let fname = entry.file_name().to_string_lossy().to_string();
                if fname == "emulated" || fname == "self" || fname.starts_with('.') {
                    continue;
                }
                let p = entry.path().join("Download").join("SoftDrop");
                volumes.push(StorageVolumeInfo {
                    name: format!("SD Card ({fname})"),
                    path: p.to_string_lossy().to_string(),
                    kind: "sdcard".to_string(),
                });
            }
        }
        let app_str = current_dir.to_string_lossy().to_string();
        if !volumes.iter().any(|v| v.path == app_str) {
            volumes.push(StorageVolumeInfo {
                name: "App storage".to_string(),
                path: app_str,
                kind: "internal".to_string(),
            });
        }
    }

    #[cfg(not(target_os = "android"))]
    {
        volumes.push(StorageVolumeInfo {
            name: "Current save folder".to_string(),
            path: current_dir.to_string_lossy().to_string(),
            kind: "internal".to_string(),
        });
    }

    volumes
}

fn default_device_name() -> String {
    #[cfg(target_os = "android")]
    {
        "Android".to_string()
    }
    #[cfg(not(target_os = "android"))]
    {
        std::env::var("HOSTNAME")
            .or_else(|_| std::env::var("COMPUTERNAME"))
            .or_else(|_| std::fs::read_to_string("/etc/hostname"))
            .map(|s| s.trim().to_string())
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "SoftDrop Desktop".to_string())
    }
}

async fn wait_for_local_port(cell: &OnceLock<u16>) -> Result<u16, String> {
    for _ in 0..100 {
        if let Some(&port) = cell.get() {
            return Ok(port);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    Err("Local SoftDrop server did not start in time.".to_string())
}

fn extract_session_cookie(headers: &reqwest::header::HeaderMap) -> Option<String> {
    for val in headers.get_all(SET_COOKIE) {
        if let Ok(s) = val.to_str() {
            if let Some(first) = s.split(';').next() {
                if first.trim().starts_with("softdrop_sid=") {
                    return Some(first.trim().to_string());
                }
            }
        }
    }
    None
}

fn normalize_base_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Enter a host address such as 192.168.1.17:5331".to_string());
    }
    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    };
    let parsed = Url::parse(&with_scheme).map_err(|_| "Invalid host address.".to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("Address must use http or https.".to_string());
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| "Address is missing a hostname or IP.".to_string())?;
    let port = parsed.port().unwrap_or(5331);
    Ok(format!("{}://{}:{}", parsed.scheme(), host, port))
}

async fn restart_ws_bridge(app: AppHandle, state: &NativeState, target: ConnectionTarget) {
    let mut guard = state.ws_task.lock().await;
    if let Some(handle) = guard.take() {
        handle.abort();
    }

    let ua = state.user_agent.clone();
    let uploads_ref = Arc::clone(&state.uploads);
    let handle = tokio::spawn(async move {
        let mut retry_ms = 1000u64;
        loop {
            let ws_base = target
                .base_url
                .replacen("https://", "wss://", 1)
                .replacen("http://", "ws://", 1);
            let ws_url = format!("{ws_base}/ws");

            let req = match ws_url.into_client_request() {
                Ok(mut r) => {
                    if let Ok(v) = target.cookie.parse() {
                        r.headers_mut().insert("Cookie", v);
                    }
                    if let Ok(v) = ua.parse() {
                        r.headers_mut().insert("User-Agent", v);
                    }
                    r
                }
                Err(_) => break,
            };

            if let Ok((ws_stream, _)) = tokio_tungstenite::connect_async(req).await {
                retry_ms = 1000;
                let _ = app.emit("softdrop-ws-status", json!({ "state": "connected" }));
                let (mut write, mut read) = ws_stream.split();
                while let Some(msg) = read.next().await {
                    match msg {
                        Ok(WsMessage::Text(txt)) => {
                            if let Ok(val) = serde_json::from_str::<Value>(txt.as_str()) {
                                if val.get("type").and_then(|v| v.as_str()) == Some("upload_removed") {
                                    if let Some(removed_id) = val.get("id").and_then(|v| v.as_str()) {
                                        let active: Vec<ActiveUploadControl> = uploads_ref
                                            .lock()
                                            .await
                                            .values()
                                            .cloned()
                                            .collect();
                                        for ctrl in active {
                                            if ctrl.server_upload_id.read().await.as_deref() == Some(removed_id) {
                                                ctrl.cancelled_by_host.store(true, Ordering::Relaxed);
                                                ctrl.cancelled.store(true, Ordering::Relaxed);
                                            }
                                        }
                                    }
                                }
                                let _ = app.emit("softdrop-ws", val);
                            }
                        }
                        Ok(WsMessage::Ping(payload)) => {
                            if write.send(WsMessage::Pong(payload)).await.is_err() {
                                break;
                            }
                        }
                        Ok(WsMessage::Close(_)) => break,
                        Err(_) => break,
                        _ => {}
                    }
                }
            }

            let _ = app.emit("softdrop-ws-status", json!({ "state": "reconnecting" }));
            tokio::time::sleep(Duration::from_millis(retry_ms)).await;
            retry_ms = (retry_ms * 3 / 2).min(6000);
        }
    });

    *guard = Some(handle);
}

#[tauri::command]
async fn native_get_settings(state: State<'_, NativeState>) -> Result<AppSettingsInfo, String> {
    let local_port = wait_for_local_port(&state.local_port).await.unwrap_or(5331);
    let dir = state.storage_dir.read().await.clone();
    let target = state.target.read().await.clone();
    let mode = match target.as_ref() {
        Some(t) if t.is_host_mode => "host".to_string(),
        Some(_) => "client".to_string(),
        None => "idle".to_string(),
    };

    Ok(AppSettingsInfo {
        version: APP_VERSION.to_string(),
        platform: state.platform.clone(),
        storage_dir: dir.to_string_lossy().to_string(),
        ask_every_time: state.ask_every_time.load(Ordering::Relaxed),
        transfer_config: state.transfer_config.read().await.clone(),
        storage_volumes: detect_storage_volumes(&dir),
        local_port,
        target_url: target.map(|t| t.base_url),
        mode,
        can_pick_folder: cfg!(not(target_os = "android")),
        has_qr_scanner: cfg!(any(target_os = "android", target_os = "ios")),
    })
}

#[tauri::command]
async fn native_set_save_preferences(
    state: State<'_, NativeState>,
    save_dir: Option<String>,
    ask_every_time: Option<bool>,
) -> Result<AppSettingsInfo, String> {
    if let Some(dir_str) = save_dir {
        let p = PathBuf::from(dir_str.trim());
        if !dir_str.trim().is_empty() {
            let _ = tokio::fs::create_dir_all(&p).await;
            *state.storage_dir.write().await = p;
        }
    }
    if let Some(ask) = ask_every_time {
        state.ask_every_time.store(ask, Ordering::Relaxed);
    }
    let dir = state.storage_dir.read().await.clone();
    let ask = state.ask_every_time.load(Ordering::Relaxed);
    let cfg = state.transfer_config.read().await.clone();
    save_settings(&state.settings_path, &dir, ask, &cfg);
    native_get_settings(state).await
}

#[tauri::command]
async fn native_set_transfer_config(
    state: State<'_, NativeState>,
    config: TransferConfig,
) -> Result<AppSettingsInfo, String> {
    let clean = config.sanitize();
    *state.transfer_config.write().await = clean.clone();
    let dir = state.storage_dir.read().await.clone();
    let ask = state.ask_every_time.load(Ordering::Relaxed);
    save_settings(&state.settings_path, &dir, ask, &clean);
    native_get_settings(state).await
}

#[tauri::command]
async fn native_choose_save_folder(
    app: AppHandle,
    state: State<'_, NativeState>,
) -> Result<Option<String>, String> {
    #[cfg(target_os = "android")]
    {
        let _ = (app, state);
        return Err("Select a storage volume above or enable Ask every time to save to SD card.".to_string());
    }

    #[cfg(not(target_os = "android"))]
    {
        let app_clone = app.clone();
        let picked = tokio::task::spawn_blocking(move || {
            app_clone
                .dialog()
                .file()
                .set_title("Choose SoftDrop save folder")
                .blocking_pick_folder()
        })
        .await
        .map_err(|e| format!("Folder picker failed: {e}"))?;

        let Some(fp) = picked else {
            return Ok(None);
        };
        let path = fp
            .into_path()
            .map_err(|_| "Could not resolve selected folder.".to_string())?;
        tokio::fs::create_dir_all(&path)
            .await
            .map_err(|e| format!("Cannot use selected folder: {e}"))?;

        *state.storage_dir.write().await = path.clone();
        let ask = state.ask_every_time.load(Ordering::Relaxed);
        let cfg = state.transfer_config.read().await.clone();
        save_settings(&state.settings_path, &path, ask, &cfg);
        Ok(Some(path.to_string_lossy().to_string()))
    }
}

#[tauri::command]
async fn native_enter_host_mode(
    app: AppHandle,
    state: State<'_, NativeState>,
) -> Result<Value, String> {
    let port = wait_for_local_port(&state.local_port).await?;
    let base_url = format!("http://127.0.0.1:{port}");
    let resp = state
        .http
        .get(format!("{base_url}/api/session"))
        .header(USER_AGENT, &state.user_agent)
        .send()
        .await
        .map_err(|e| format!("Could not reach local SoftDrop server: {e}"))?;

    let cookie = extract_session_cookie(resp.headers())
        .ok_or_else(|| "Local host did not return a session cookie.".to_string())?;
    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid session response: {e}"))?;

    let target = ConnectionTarget {
        base_url,
        cookie,
        is_host_mode: true,
    };
    if let Some(st) = state.local_state.get() {
        st.set_discoverable(true);
    }
    *state.target.write().await = Some(target.clone());
    restart_ws_bridge(app, &state, target).await;
    Ok(body)
}

#[tauri::command]
async fn native_discover_hosts() -> Result<Vec<DiscoveredHost>, String> {
    let local_ifaces = softdrop::state::detect_network_interfaces(5331);
    let local_ips: HashSet<String> = local_ifaces.iter().map(|i| i.ip.clone()).collect();

    let sock = tokio::net::UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0))
        .await
        .map_err(|e| format!("Could not open discovery socket: {e}"))?;
    let _ = sock.set_broadcast(true);

    let mut targets: Vec<SocketAddr> = vec![SocketAddr::new(
        IpAddr::V4(Ipv4Addr::BROADCAST),
        softdrop::DISCOVERY_PORT,
    )];
    for iface in &local_ifaces {
        if let Ok(ip) = iface.ip.parse::<Ipv4Addr>() {
            let [a, b, c, _] = ip.octets();
            targets.push(SocketAddr::new(
                IpAddr::V4(Ipv4Addr::new(a, b, c, 255)),
                softdrop::DISCOVERY_PORT,
            ));
            targets.push(SocketAddr::new(
                IpAddr::V4(Ipv4Addr::new(a, b, c, 1)),
                softdrop::DISCOVERY_PORT,
            ));
        }
    }

    for addr in &targets {
        let _ = sock.send_to(softdrop::DISCOVERY_PROBE, addr).await;
    }

    let mut found: HashMap<(String, u16), DiscoveredHost> = HashMap::new();
    let deadline = Instant::now() + Duration::from_millis(650);
    let mut buf = [0u8; 512];
    loop {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let remain = deadline - now;
        match tokio::time::timeout(remain, sock.recv_from(&mut buf)).await {
            Ok(Ok((n, src))) => {
                let ip = src.ip().to_string();
                if src.ip().is_loopback() || local_ips.contains(&ip) {
                    continue;
                }
                if let Ok(val) = serde_json::from_slice::<Value>(&buf[..n]) {
                    if val.get("magic").and_then(|v| v.as_str()) != Some("SOFTDROP_HOST_V1") {
                        continue;
                    }
                    let port = val
                        .get("port")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(5331) as u16;
                    let host_name = val
                        .get("host_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("SoftDrop Host")
                        .to_string();
                    found.entry((ip.clone(), port)).or_insert_with(|| DiscoveredHost {
                        host_name,
                        url: format!("{ip}:{port}"),
                        ip,
                        port,
                    });
                }
            }
            _ => break,
        }
    }

    let mut out: Vec<DiscoveredHost> = found.into_values().collect();
    out.sort_by(|a, b| a.host_name.cmp(&b.host_name));
    Ok(out)
}

#[tauri::command]
async fn native_connect_pin(
    app: AppHandle,
    state: State<'_, NativeState>,
    address: String,
    pin: String,
    device_name: Option<String>,
) -> Result<Value, String> {
    let base_url = normalize_base_url(&address)?;
    let resp = state
        .http
        .post(format!("{base_url}/api/pair/pin"))
        .header(USER_AGENT, &state.user_agent)
        .json(&json!({
            "pin": pin,
            "device_name": device_name.filter(|s| !s.trim().is_empty())
        }))
        .send()
        .await
        .map_err(|_| {
            "Could not reach that host. Check that both devices are on the same network."
                .to_string()
        })?;

    let status = resp.status();
    let cookie = extract_session_cookie(resp.headers());
    let body: Value = resp.json().await.unwrap_or_else(|_| json!({}));

    if !status.is_success() {
        let msg = body
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("Could not pair with host.");
        return Err(msg.to_string());
    }

    let cookie = cookie.ok_or_else(|| "Host did not issue a session cookie.".to_string())?;
    let target = ConnectionTarget {
        base_url,
        cookie,
        is_host_mode: false,
    };
    *state.target.write().await = Some(target.clone());
    restart_ws_bridge(app, &state, target).await;
    Ok(body)
}

#[tauri::command]
async fn native_connect_pair_url(
    app: AppHandle,
    state: State<'_, NativeState>,
    pair_url: String,
) -> Result<Value, String> {
    let trimmed = pair_url.trim();
    let parsed = Url::parse(trimmed).map_err(|_| "Invalid QR pair URL.".to_string())?;
    let host = parsed
        .host_str()
        .ok_or_else(|| "QR URL is missing a host.".to_string())?;
    let port = parsed.port().unwrap_or(5331);
    let base_url = format!("{}://{}:{}", parsed.scheme(), host, port);

    let pair_resp = state
        .http_no_redirect
        .get(trimmed)
        .header(USER_AGENT, &state.user_agent)
        .send()
        .await
        .map_err(|_| {
            "Could not reach host from QR link. Check that both devices use the same Wi-Fi."
                .to_string()
        })?;

    let cookie = extract_session_cookie(pair_resp.headers())
        .ok_or_else(|| "QR link expired or invalid. Scan a fresh QR code.".to_string())?;

    let sess_resp = state
        .http
        .get(format!("{base_url}/api/session"))
        .header(USER_AGENT, &state.user_agent)
        .header(COOKIE, &cookie)
        .send()
        .await
        .map_err(|e| format!("Failed to confirm session: {e}"))?;

    let body: Value = sess_resp
        .json()
        .await
        .map_err(|e| format!("Invalid session response: {e}"))?;
    if !body.get("paired").and_then(|v| v.as_bool()).unwrap_or(false) {
        return Err("Session could not be verified.".to_string());
    }

    let target = ConnectionTarget {
        base_url,
        cookie,
        is_host_mode: false,
    };
    *state.target.write().await = Some(target.clone());
    restart_ws_bridge(app, &state, target).await;
    Ok(body)
}

#[tauri::command]
async fn native_disconnect(state: State<'_, NativeState>) -> Result<(), String> {
    if let Some(st) = state.local_state.get() {
        st.set_discoverable(false);
    }
    if let Some(handle) = state.ws_task.lock().await.take() {
        handle.abort();
    }
    let controls: Vec<ActiveUploadControl> = state
        .uploads
        .lock()
        .await
        .drain()
        .map(|(_, c)| c)
        .collect();
    for ctrl in controls {
        ctrl.cancelled.store(true, Ordering::Relaxed);
    }
    let dl_flags: Vec<Arc<AtomicBool>> = state
        .downloads
        .lock()
        .await
        .drain()
        .map(|(_, f)| f)
        .collect();
    for flag in dl_flags {
        flag.store(true, Ordering::Relaxed);
    }
    let prev_target = state.target.write().await.take();
    if let Some(target) = prev_target {
        if !target.is_host_mode {
            let _ = state
                .http
                .post(format!("{}/api/session/disconnect", target.base_url))
                .timeout(Duration::from_millis(1500))
                .header(USER_AGENT, &state.user_agent)
                .header(COOKIE, &target.cookie)
                .send()
                .await;
        }
    }
    Ok(())
}

#[tauri::command]
async fn native_cancel_transfer(
    state: State<'_, NativeState>,
    transfer_id: String,
) -> Result<(), String> {
    if let Some(ctrl) = state.uploads.lock().await.remove(&transfer_id) {
        ctrl.cancelled.store(true, Ordering::Relaxed);
        let server_id = ctrl.server_upload_id.read().await.clone();
        if let (Some(sid), Some(target)) = (server_id, state.target.read().await.clone()) {
            let _ = state
                .http
                .delete(format!("{}/api/uploads/{sid}", target.base_url))
                .header(USER_AGENT, &state.user_agent)
                .header(COOKIE, &target.cookie)
                .send()
                .await;
        }
    }
    if let Some(flag) = state.downloads.lock().await.remove(&transfer_id) {
        flag.store(true, Ordering::Relaxed);
    }
    Ok(())
}

#[tauri::command]
async fn native_api_request(
    state: State<'_, NativeState>,
    method: String,
    path: String,
    body: Option<Value>,
) -> Result<Value, String> {
    let target = state
        .target
        .read()
        .await
        .clone()
        .ok_or_else(|| "Not connected to any SoftDrop host.".to_string())?;

    let url = format!("{}{}", target.base_url, path);
    let http_method = reqwest::Method::from_bytes(method.as_bytes())
        .map_err(|_| format!("Invalid HTTP method: {method}"))?;

    let mut req = state
        .http
        .request(http_method, url)
        .header(USER_AGENT, &state.user_agent)
        .header(COOKIE, &target.cookie);

    if let Some(json_body) = body {
        req = req.json(&json_body);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("Network request failed: {e}"))?;

    let status = resp.status();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err("UNAUTHORIZED".to_string());
    }
    if status == reqwest::StatusCode::NO_CONTENT {
        return Ok(Value::Null);
    }

    let data: Value = resp.json().await.unwrap_or_else(|_| json!({}));
    if !status.is_success() {
        let msg = data
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("Request failed.");
        return Err(msg.to_string());
    }
    Ok(data)
}

#[tauri::command]
fn native_open_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        return Err("Only http and https URLs can be opened.".to_string());
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("Could not open URL: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("Could not open URL: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", trimmed])
            .spawn()
            .map_err(|e| format!("Could not open URL: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "android")]
    {
        let _ = trimmed;
        Ok(())
    }
}

#[tauri::command]
async fn native_get_media_proxy(state: State<'_, NativeState>) -> Result<MediaProxyInfo, String> {
    let port = wait_for_local_port(&state.media_proxy_port).await?;
    Ok(MediaProxyInfo {
        base_url: format!("http://127.0.0.1:{port}"),
        token: state.media_token.clone(),
    })
}

#[tauri::command]
async fn native_fetch_preview(
    state: State<'_, NativeState>,
    file_id: String,
    mime: String,
) -> Result<NativePreviewResult, String> {
    let target = state
        .target
        .read()
        .await
        .clone()
        .ok_or_else(|| "Not connected to any SoftDrop host.".to_string())?;

    let range_end = MAX_TEXT_PREVIEW_BYTES - 1;
    let resp = state
        .http
        .get(format!("{}/api/files/{file_id}?inline=1", target.base_url))
        .header(USER_AGENT, &state.user_agent)
        .header(COOKIE, &target.cookie)
        .header(RANGE, format!("bytes=0-{range_end}"))
        .send()
        .await
        .map_err(|e| format!("Could not load preview: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Preview unavailable (HTTP {})", resp.status()));
    }

    let is_partial = resp.status() == reqwest::StatusCode::PARTIAL_CONTENT;
    let total_from_range = resp
        .headers()
        .get("content-range")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.rsplit('/').next())
        .and_then(|n| n.parse::<usize>().ok());

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Preview transfer failed: {e}"))?;

    let truncated = total_from_range
        .map(|tot| tot > MAX_TEXT_PREVIEW_BYTES)
        .unwrap_or(is_partial && bytes.len() >= MAX_TEXT_PREVIEW_BYTES);

    let slice = &bytes[..bytes.len().min(MAX_TEXT_PREVIEW_BYTES)];
    let text = String::from_utf8_lossy(slice).to_string();

    Ok(NativePreviewResult {
        kind: "text".to_string(),
        mime,
        text: Some(text),
        truncated,
    })
}

fn convert_dialog_path(fp: tauri_plugin_dialog::FilePath) -> tauri_plugin_fs::FilePath {
    match fp {
        tauri_plugin_dialog::FilePath::Url(u) => tauri_plugin_fs::FilePath::Url(u),
        tauri_plugin_dialog::FilePath::Path(p) => tauri_plugin_fs::FilePath::Path(p),
    }
}

fn percent_decode_lossy(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn extract_display_name(fp: &tauri_plugin_dialog::FilePath) -> String {
    match fp {
        tauri_plugin_dialog::FilePath::Path(p) => p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".to_string()),
        tauri_plugin_dialog::FilePath::Url(u) => {
            let raw_seg = u.path_segments().and_then(|s| s.last()).unwrap_or("file");
            let decoded = percent_decode_lossy(raw_seg);
            let after_slash = decoded.rsplit(['/', '\\']).next().unwrap_or(&decoded);
            let after_colon = after_slash.rsplit(':').next().unwrap_or(after_slash);
            let trimmed = after_colon.trim();
            if trimmed.is_empty() {
                "file".to_string()
            } else {
                trimmed.to_string()
            }
        }
    }
}

fn detect_extension_from_magic(header: &[u8]) -> Option<&'static str> {
    if header.len() >= 3 && header[0] == 0xFF && header[1] == 0xD8 && header[2] == 0xFF {
        return Some("jpg");
    }
    if header.len() >= 8 && &header[0..8] == b"\x89PNG\r\n\x1a\n" {
        return Some("png");
    }
    if header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WEBP" {
        return Some("webp");
    }
    if header.len() >= 6 && (&header[0..6] == b"GIF87a" || &header[0..6] == b"GIF89a") {
        return Some("gif");
    }
    if header.len() >= 12 && &header[4..8] == b"ftyp" {
        let brand = &header[8..12];
        if brand == b"heic" || brand == b"heix" || brand == b"mif1" {
            return Some("heic");
        }
        return Some("mp4");
    }
    if header.len() >= 4 && &header[0..4] == b"%PDF" {
        return Some("pdf");
    }
    if header.len() >= 4 && &header[0..4] == b"PK\x03\x04" {
        return Some("zip");
    }
    if header.len() >= 3 && &header[0..3] == b"ID3" {
        return Some("mp3");
    }
    if header.len() >= 4 && &header[0..4] == b"OggS" {
        return Some("ogg");
    }
    if header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WAVE" {
        return Some("wav");
    }
    if header.len() >= 4 && &header[0..4] == b"\x1A\x45\xDF\xA3" {
        return Some("mkv");
    }
    None
}

fn ensure_file_extension(mut name: String, file: &mut std::fs::File) -> String {
    let has_ext = name
        .rsplit_once('.')
        .map(|(stem, ext)| !stem.is_empty() && !ext.is_empty() && ext.len() <= 8)
        .unwrap_or(false);
    if has_ext {
        return name;
    }

    let mut header = [0u8; 32];
    if let Ok(n) = file.read(&mut header) {
        let _ = file.seek(SeekFrom::Start(0));
        if let Some(ext) = detect_extension_from_magic(&header[..n]) {
            if name.chars().all(|c| c.is_ascii_digit()) {
                let prefix = match ext {
                    "jpg" | "png" | "webp" | "gif" | "heic" => "photo",
                    "mp4" | "mkv" => "video",
                    "mp3" | "ogg" | "wav" => "audio",
                    _ => "file",
                };
                name = format!("{prefix}_{name}.{ext}");
            } else {
                name = format!("{name}.{ext}");
            }
        }
    }
    name
}

#[derive(Deserialize)]
struct InitChunkResp {
    id: String,
    chunk_size: u64,
    #[serde(default)]
    received_chunks: Vec<u64>,
}

#[tauri::command]
async fn native_pick_and_upload(
    app: AppHandle,
    state: State<'_, NativeState>,
) -> Result<Vec<Value>, String> {
    let target = state
        .target
        .read()
        .await
        .clone()
        .ok_or_else(|| "Not connected to any SoftDrop host.".to_string())?;

    let app_for_dialog = app.clone();
    let picked = tokio::task::spawn_blocking(move || {
        app_for_dialog.dialog().file().blocking_pick_files()
    })
    .await
    .map_err(|e| format!("File picker failed: {e}"))?;

    let Some(paths) = picked else {
        return Ok(Vec::new());
    };
    if paths.is_empty() {
        return Ok(Vec::new());
    }

    let mut uploaded_all = Vec::new();
    for dialog_path in paths {
        let raw_name = extract_display_name(&dialog_path);
        let fs_path = convert_dialog_path(dialog_path);
        let mut opts = FsOpenOptions::new();
        opts.read(true);
        let mut std_file = app
            .fs()
            .open(fs_path, opts)
            .map_err(|e| format!("Could not open {raw_name}: {e}"))?;

        let name = ensure_file_extension(raw_name, &mut std_file);

        let mut total_size = std_file.metadata().map(|m| m.len()).unwrap_or(0);
        if total_size == 0 {
            if let Ok(end) = std_file.seek(SeekFrom::End(0)) {
                total_size = end;
                let _ = std_file.seek(SeekFrom::Start(0));
            }
        }

        let created = upload_std_file_native(
            &app,
            &state,
            &target,
            std_file,
            name,
            total_size,
            None,
        )
        .await?;
        uploaded_all.extend(created);
    }

    Ok(uploaded_all)
}

#[cfg(not(target_os = "android"))]
fn crc32_update(mut crc: u32, data: &[u8]) -> u32 {
    crc = !crc;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB88320 & mask);
        }
    }
    !crc
}

#[cfg(not(target_os = "android"))]
fn pack_folder_to_stored_zip(folder: &std::path::Path, out_zip: &std::path::Path) -> Result<u64, String> {
    use std::io::Write;
    const MAX_ZIP32_BYTES: u64 = 3_900_000_000;

    fn collect_files(
        root: &std::path::Path,
        dir: &std::path::Path,
        out: &mut Vec<(String, PathBuf, u64)>,
        total_acc: &mut u64,
    ) -> Result<(), String> {
        let entries = std::fs::read_dir(dir).map_err(|e| format!("Could not read folder: {e}"))?;
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                collect_files(root, &path, out, total_acc)?;
            } else if meta.is_file() {
                let len = meta.len();
                *total_acc = total_acc.saturating_add(len);
                if *total_acc > MAX_ZIP32_BYTES {
                    return Err("Folder exceeds 3.9 GB ZIP archive limit. Send large files directly instead.".to_string());
                }
                if let Ok(rel) = path.strip_prefix(root) {
                    let rel_str = rel
                        .components()
                        .map(|c| c.as_os_str().to_string_lossy().to_string())
                        .collect::<Vec<_>>()
                        .join("/");
                    if !rel_str.is_empty() {
                        out.push((rel_str, path, len));
                    }
                }
            }
        }
        Ok(())
    }

    let mut files = Vec::new();
    let mut total_data = 0u64;
    collect_files(folder, folder, &mut files, &mut total_data)?;
    if files.is_empty() {
        return Err("Selected folder is empty.".to_string());
    }

    struct CentralEntry {
        name: Vec<u8>,
        crc: u32,
        size: u32,
        local_offset: u32,
    }

    let out_file = std::fs::File::create(out_zip).map_err(|e| format!("Could not create zip: {e}"))?;
    let mut w = std::io::BufWriter::with_capacity(512 * 1024, out_file);
    let mut offset: u64 = 0;
    let mut central: Vec<CentralEntry> = Vec::with_capacity(files.len());
    let mut buf = vec![0u8; 256 * 1024];

    for (rel_name, src_path, file_len) in files {
        let mut src = match std::fs::File::open(&src_path) {
            Ok(f) => f,
            Err(_) => continue,
        };
        let mut crc = 0u32;
        let mut actual_len = 0u64;
        loop {
            let n = src.read(&mut buf).map_err(|e| format!("Read failed: {e}"))?;
            if n == 0 {
                break;
            }
            crc = crc32_update(crc, &buf[..n]);
            actual_len += n as u64;
        }
        let size32 = actual_len.min(file_len) as u32;
        let name_bytes = rel_name.into_bytes();
        if offset > u32::MAX as u64 {
            return Err("Archive exceeded 4 GB ZIP limit.".to_string());
        }
        let local_offset = offset as u32;

        // Local file header (STORED, UTF-8 flag 0x0800)
        w.write_all(&0x04034b50u32.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&20u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0x0800u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&crc.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&size32.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&size32.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&(name_bytes.len() as u16).to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&name_bytes).map_err(|e| e.to_string())?;
        offset += 30 + name_bytes.len() as u64;

        src.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        let mut remaining = size32 as u64;
        while remaining > 0 {
            let to_read = (remaining as usize).min(buf.len());
            let n = src.read(&mut buf[..to_read]).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            w.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            offset += n as u64;
            remaining -= n as u64;
        }

        central.push(CentralEntry {
            name: name_bytes,
            crc,
            size: size32,
            local_offset,
        });
    }

    let cd_offset = offset as u32;
    let mut cd_size: u64 = 0;
    for entry in &central {
        w.write_all(&0x02014b50u32.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&20u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&20u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0x0800u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&entry.crc.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&entry.size.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&entry.size.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&(entry.name.len() as u16).to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&0u32.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&entry.local_offset.to_le_bytes()).map_err(|e| e.to_string())?;
        w.write_all(&entry.name).map_err(|e| e.to_string())?;
        cd_size += 46 + entry.name.len() as u64;
    }

    let count16 = central.len().min(u16::MAX as usize) as u16;
    w.write_all(&0x06054b50u32.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&count16.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&count16.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&(cd_size as u32).to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&cd_offset.to_le_bytes()).map_err(|e| e.to_string())?;
    w.write_all(&0u16.to_le_bytes()).map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())?;

    Ok(offset + cd_size + 22)
}

#[tauri::command]
async fn native_pick_and_upload_folder(
    app: AppHandle,
    state: State<'_, NativeState>,
) -> Result<Vec<Value>, String> {
    #[cfg(target_os = "android")]
    {
        let _ = (app, state);
        return Err("Folder zipping is available on desktop.".to_string());
    }

    #[cfg(not(target_os = "android"))]
    {
        let target = state
            .target
            .read()
            .await
            .clone()
            .ok_or_else(|| "Not connected to any SoftDrop host.".to_string())?;

        let app_clone = app.clone();
        let picked = tokio::task::spawn_blocking(move || {
            app_clone
                .dialog()
                .file()
                .set_title("Choose a folder to send as ZIP")
                .blocking_pick_folder()
        })
        .await
        .map_err(|e| format!("Folder picker failed: {e}"))?;

        let Some(fp) = picked else {
            return Ok(Vec::new());
        };
        let folder_path = fp
            .into_path()
            .map_err(|_| "Could not resolve selected folder.".to_string())?;
        let folder_name = folder_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "folder".to_string());
        let zip_name = softdrop::state::sanitize_filename(&format!("{folder_name}.zip"));
        let tmp_zip = std::env::temp_dir().join(format!(
            "softdrop_folder_{}_{}",
            softdrop::state::now_millis(),
            zip_name
        ));

        let src_clone = folder_path.clone();
        let tmp_clone = tmp_zip.clone();
        let zip_size = tokio::task::spawn_blocking(move || {
            pack_folder_to_stored_zip(&src_clone, &tmp_clone)
        })
        .await
        .map_err(|e| format!("ZIP task failed: {e}"))??;

        let std_file = std::fs::File::open(&tmp_zip)
            .map_err(|e| format!("Could not open temporary zip: {e}"))?;

        let res = upload_std_file_native(
            &app,
            &state,
            &target,
            std_file,
            zip_name,
            zip_size,
            None,
        )
        .await;
        let _ = std::fs::remove_file(&tmp_zip);
        res
    }
}

#[tauri::command]
async fn native_upload_local_path(
    app: AppHandle,
    state: State<'_, NativeState>,
    file_path: String,
    display_name: String,
    delete_after: bool,
    icon_data_url: Option<String>,
) -> Result<Vec<Value>, String> {
    let target = state
        .target
        .read()
        .await
        .clone()
        .ok_or_else(|| "Not connected to any SoftDrop host.".to_string())?;

    let path = PathBuf::from(&file_path);
    let std_file = std::fs::File::open(&path)
        .map_err(|e| format!("Could not open {display_name}: {e}"))?;
    let total_size = std_file.metadata().map(|m| m.len()).unwrap_or(0);
    let clean_name = softdrop::state::sanitize_filename(&display_name);

    let res = upload_std_file_native(
        &app,
        &state,
        &target,
        std_file,
        clean_name,
        total_size,
        icon_data_url,
    )
    .await;

    if delete_after {
        let _ = std::fs::remove_file(&path);
    }

    res
}

async fn upload_std_file_native(
    app: &AppHandle,
    state: &NativeState,
    target: &ConnectionTarget,
    mut std_file: std::fs::File,
    name: String,
    total_size: u64,
    icon_data_url: Option<String>,
) -> Result<Vec<Value>, String> {
    let transfer_id = format!("up-{}", softdrop::state::now_millis());
    let cancelled = Arc::new(AtomicBool::new(false));
    let cancelled_by_host = Arc::new(AtomicBool::new(false));
    let server_id_cell = Arc::new(RwLock::new(None::<String>));

    state.uploads.lock().await.insert(
        transfer_id.clone(),
        ActiveUploadControl {
            cancelled: Arc::clone(&cancelled),
            cancelled_by_host: Arc::clone(&cancelled_by_host),
            server_upload_id: Arc::clone(&server_id_cell),
        },
    );

    let started = Instant::now();
    let http = &state.http;
    let ua = &state.user_agent;

    let emit_progress =
        |loaded: u64, status: &str, note: Option<String>, server_id: Option<String>| {
            let elapsed = started.elapsed().as_secs_f64().max(0.05);
            let speed_bps = (loaded as f64 / elapsed) as u64;
            let _ = app.emit(
                "native-transfer-progress",
                NativeTransferProgress {
                    id: transfer_id.clone(),
                    direction: "upload".to_string(),
                    server_upload_id: server_id,
                    name: name.clone(),
                    loaded,
                    total: total_size,
                    speed_bps,
                    status: status.to_string(),
                    note,
                },
            );
        };

    emit_progress(0, "active", None, None);

    if total_size <= CHUNK_THRESHOLD {
        let bytes = tokio::task::spawn_blocking(move || {
            let mut buf = Vec::with_capacity(total_size as usize);
            std_file.read_to_end(&mut buf)?;
            Ok::<Vec<u8>, std::io::Error>(buf)
        })
        .await
        .map_err(|e| format!("Read task failed: {e}"))?
        .map_err(|e| format!("Read failed: {e}"))?;

        if cancelled.load(Ordering::Relaxed) {
            state.uploads.lock().await.remove(&transfer_id);
            emit_progress(0, "cancelled", None, None);
            return Ok(Vec::new());
        }

        let encoded_name = url::form_urlencoded::byte_serialize(name.as_bytes()).collect::<String>();
        let byte_len = bytes.len();
        let resp = http
            .post(format!(
                "{}/api/files/stream?name={encoded_name}",
                target.base_url
            ))
            .header(USER_AGENT, ua)
            .header(COOKIE, &target.cookie)
            .header(CONTENT_LENGTH, byte_len.to_string())
            .header("Content-Type", "application/octet-stream")
            .body(bytes)
            .send()
            .await
            .map_err(|e| {
                emit_progress(0, "error", Some(e.to_string()), None);
                format!("Upload failed: {e}")
            })?;

        state.uploads.lock().await.remove(&transfer_id);
        if !resp.status().is_success() {
            emit_progress(0, "error", Some("Upload rejected".to_string()), None);
            return Err(format!("Upload failed (HTTP {})", resp.status()));
        }
        let mut created: Vec<Value> = resp.json().await.unwrap_or_default();
        if let Some(icon) = icon_data_url.filter(|s| !s.is_empty()) {
            if let Some(first_id) = created
                .first()
                .and_then(|v| v.get("id"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
            {
                if let Ok(icon_resp) = http
                    .post(format!("{}/api/files/{first_id}/icon", target.base_url))
                    .header(USER_AGENT, ua)
                    .header(COOKIE, &target.cookie)
                    .json(&json!({ "icon_data_url": icon }))
                    .send()
                    .await
                {
                    if icon_resp.status().is_success() {
                        if let Ok(updated) = icon_resp.json::<Value>().await {
                            created[0] = updated;
                        }
                    }
                }
            }
        }
        emit_progress(total_size, "done", None, None);
        return Ok(created);
    }

    let cfg = state.transfer_config.read().await.clone().sanitize();
    let concurrency = (cfg.upload_parallel as usize).clamp(1, 6);
    let max_retries = (cfg.max_retries as usize).clamp(3, 10);
    let desired_chunk: u64 = if cfg.upload_chunk_mb > 0 {
        (cfg.upload_chunk_mb as u64) * 1024 * 1024
    } else if total_size <= 20 * 1024 * 1024 {
        2 * 1024 * 1024
    } else {
        4 * 1024 * 1024
    };

    let init_resp = http
        .post(format!("{}/api/uploads/init", target.base_url))
        .header(USER_AGENT, ua)
        .header(COOKIE, &target.cookie)
        .json(&json!({
            "name": name,
            "size": total_size,
            "chunk_size": desired_chunk,
            "icon_data_url": icon_data_url,
        }))
        .send()
        .await
        .map_err(|e| {
            emit_progress(0, "error", Some(e.to_string()), None);
            format!("Could not start upload: {e}")
        })?;

    if !init_resp.status().is_success() {
        state.uploads.lock().await.remove(&transfer_id);
        emit_progress(0, "error", Some("Server refused upload".to_string()), None);
        return Err(format!("Upload init failed (HTTP {})", init_resp.status()));
    }

    let init: InitChunkResp = init_resp
        .json()
        .await
        .map_err(|e| format!("Invalid init response: {e}"))?;

    *server_id_cell.write().await = Some(init.id.clone());

    let chunk_size = init.chunk_size;
    let total_chunks = total_size.div_ceil(chunk_size);
    let already_done: HashSet<u64> = init.received_chunks.into_iter().collect();

    let mut resumed_bytes = 0u64;
    for &idx in &already_done {
        let start = idx * chunk_size;
        if start < total_size {
            resumed_bytes += (total_size - start).min(chunk_size);
        }
    }

    let sent_bytes = Arc::new(AtomicU64::new(resumed_bytes));
    emit_progress(
        resumed_bytes,
        "active",
        if resumed_bytes > 0 {
            Some("resuming".to_string())
        } else {
            None
        },
        Some(init.id.clone()),
    );

    let (tx, rx) = mpsc::channel::<(u64, AxumBytes)>(concurrency);
    let shared_rx = Arc::new(Mutex::new(rx));

    let reader_done = already_done.clone();
    let reader_cancel = Arc::clone(&cancelled);
    let reader_handle = tokio::task::spawn_blocking(move || -> Result<(), String> {
        for idx in 0..total_chunks {
            if reader_cancel.load(Ordering::Relaxed) {
                break;
            }
            let offset = idx * chunk_size;
            let len = (total_size - offset).min(chunk_size) as usize;
            if reader_done.contains(&idx) {
                continue;
            }
            std_file
                .seek(SeekFrom::Start(offset))
                .map_err(|e| format!("Seek failed: {e}"))?;
            let mut buf = vec![0u8; len];
            std_file
                .read_exact(&mut buf)
                .map_err(|e| format!("Read failed: {e}"))?;
            if tx.blocking_send((idx, AxumBytes::from(buf))).is_err() {
                break;
            }
        }
        Ok(())
    });

    let mut workers = Vec::with_capacity(concurrency);
    for _ in 0..concurrency {
        let rx_clone = Arc::clone(&shared_rx);
        let http_clone = http.clone();
        let ua_clone = ua.to_string();
        let target_clone = target.clone();
        let upload_id = init.id.clone();
        let sent_clone = Arc::clone(&sent_bytes);
        let cancel_clone = Arc::clone(&cancelled);
        let host_cancel_clone = Arc::clone(&cancelled_by_host);
        let app_clone = app.clone();
        let tid = transfer_id.clone();
        let fname = name.clone();

        workers.push(tokio::spawn(async move {
            loop {
                if cancel_clone.load(Ordering::Relaxed) {
                    break;
                }
                let next_job = {
                    let mut guard = rx_clone.lock().await;
                    guard.recv().await
                };
                let Some((idx, data)) = next_job else {
                    break;
                };
                let len = data.len() as u64;

                let mut attempt = 0usize;
                loop {
                    if cancel_clone.load(Ordering::Relaxed) {
                        return Ok::<(), String>(());
                    }
                    let resp = http_clone
                        .put(format!(
                            "{}/api/uploads/{}/chunk/{idx}",
                            target_clone.base_url, upload_id
                        ))
                        .timeout(Duration::from_secs(25))
                        .header(USER_AGENT, &ua_clone)
                        .header(COOKIE, &target_clone.cookie)
                        .header("Content-Type", "application/octet-stream")
                        .body(data.clone())
                        .send()
                        .await;

                    match resp {
                        Ok(r) if r.status().is_success() => {
                            let new_total = sent_clone.fetch_add(len, Ordering::Relaxed) + len;
                            let elapsed = started.elapsed().as_secs_f64().max(0.05);
                            let session_delta = new_total.saturating_sub(resumed_bytes);
                            let speed_bps = (session_delta as f64 / elapsed) as u64;
                            let _ = app_clone.emit(
                                "native-transfer-progress",
                                NativeTransferProgress {
                                    id: tid.clone(),
                                    direction: "upload".to_string(),
                                    server_upload_id: Some(upload_id.clone()),
                                    name: fname.clone(),
                                    loaded: new_total,
                                    total: total_size,
                                    speed_bps,
                                    status: "active".to_string(),
                                    note: None,
                                },
                            );
                            break;
                        }
                        Ok(r)
                            if r.status() == reqwest::StatusCode::NOT_FOUND
                                || r.status() == reqwest::StatusCode::GONE =>
                        {
                            host_cancel_clone.store(true, Ordering::Relaxed);
                            cancel_clone.store(true, Ordering::Relaxed);
                            return Ok::<(), String>(());
                        }
                        Ok(r) if r.status() == reqwest::StatusCode::UNAUTHORIZED => {
                            cancel_clone.store(true, Ordering::Relaxed);
                            return Err("UNAUTHORIZED".to_string());
                        }
                        _ => {
                            if cancel_clone.load(Ordering::Relaxed) {
                                return Ok::<(), String>(());
                            }
                            attempt += 1;
                            if attempt > max_retries {
                                return Err(format!("Wi-Fi dropped while sending {fname}"));
                            }
                            let _ = app_clone.emit(
                                "native-transfer-progress",
                                NativeTransferProgress {
                                    id: tid.clone(),
                                    direction: "upload".to_string(),
                                    server_upload_id: Some(upload_id.clone()),
                                    name: fname.clone(),
                                    loaded: sent_clone.load(Ordering::Relaxed),
                                    total: total_size,
                                    speed_bps: 0,
                                    status: "active".to_string(),
                                    note: Some(format!("retrying ({attempt}/{max_retries})")),
                                },
                            );
                            tokio::time::sleep(Duration::from_millis((700 * attempt as u64).min(3500)))
                                .await;
                        }
                    }
                }
            }
            Ok::<(), String>(())
        }));
    }

    let reader_res = reader_handle
        .await
        .map_err(|e| format!("Reader panicked: {e}"))?;
    let mut worker_err: Option<String> = None;
    for w in workers {
        match w.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => worker_err = Some(e),
            Err(e) => worker_err = Some(format!("Worker error: {e}")),
        }
    }

    state.uploads.lock().await.remove(&transfer_id);

    if cancelled_by_host.load(Ordering::Relaxed) {
        emit_progress(0, "cancelled_by_host", None, Some(init.id));
        return Ok(Vec::new());
    }
    if cancelled.load(Ordering::Relaxed) {
        emit_progress(0, "cancelled", None, Some(init.id));
        return Ok(Vec::new());
    }
    if let Err(e) = reader_res {
        emit_progress(
            sent_bytes.load(Ordering::Relaxed),
            "error",
            Some(e.clone()),
            Some(init.id),
        );
        return Err(e);
    }
    if let Some(e) = worker_err {
        emit_progress(
            sent_bytes.load(Ordering::Relaxed),
            "error",
            Some(e.clone()),
            Some(init.id),
        );
        return Err(e);
    }

    let complete_resp = http
        .post(format!("{}/api/uploads/{}/complete", target.base_url, init.id))
        .header(USER_AGENT, ua)
        .header(COOKIE, &target.cookie)
        .send()
        .await
        .map_err(|e| format!("Could not complete upload: {e}"))?;

    if !complete_resp.status().is_success() {
        return Err(format!(
            "Upload finalize failed (HTTP {})",
            complete_resp.status()
        ));
    }

    let created: Vec<Value> = complete_resp.json().await.unwrap_or_default();
    emit_progress(total_size, "done", None, Some(init.id));
    Ok(created)
}

#[tauri::command]
async fn native_download_file(
    app: AppHandle,
    state: State<'_, NativeState>,
    file_id: String,
    file_name: String,
    file_size: Option<u64>,
    dest_uri: Option<String>,
    dest_label: Option<String>,
) -> Result<NativeDownloadResult, String> {
    let target = state
        .target
        .read()
        .await
        .clone()
        .ok_or_else(|| "Not connected to any SoftDrop host.".to_string())?;

    let clean_name = softdrop::state::sanitize_filename(&file_name);
    let transfer_id = format!("dl-{}", softdrop::state::now_millis());
    let cancelled = Arc::new(AtomicBool::new(false));
    state
        .downloads
        .lock()
        .await
        .insert(transfer_id.clone(), Arc::clone(&cancelled));

    let emit_dl = |loaded: u64, total: u64, started: Instant, status: &str, note: Option<String>| {
        let elapsed = started.elapsed().as_secs_f64().max(0.05);
        let speed_bps = (loaded as f64 / elapsed) as u64;
        let _ = app.emit(
            "native-transfer-progress",
            NativeTransferProgress {
                id: transfer_id.clone(),
                direction: "download".to_string(),
                server_upload_id: None,
                name: clean_name.clone(),
                loaded,
                total,
                speed_bps,
                status: status.to_string(),
                note,
            },
        );
    };

    #[cfg(target_os = "android")]
    {
        let ask = state.ask_every_time.load(Ordering::Relaxed);
        let dir = state.storage_dir.read().await.clone();

        // 1. Prefer Android SAF persisted folder URI (works for Internal & SD Card on Android 11-15)
        let saf_file = if let Some(uri_str) = dest_uri.filter(|s| !s.trim().is_empty()) {
            Url::parse(uri_str.trim()).ok().and_then(|url| {
                let mut opts = FsOpenOptions::new();
                opts.write(true).create(true).truncate(true);
                app.fs()
                    .open(tauri_plugin_fs::FilePath::Url(url), opts)
                    .ok()
                    .map(|f| {
                        let label = dest_label
                            .clone()
                            .filter(|s| !s.trim().is_empty())
                            .unwrap_or_else(|| clean_name.clone());
                        (f, label, None::<PathBuf>)
                    })
            })
        } else {
            None
        };

        // 2. Fallback to direct write when ask_every_time is off
        let direct_file = if saf_file.is_none() && !ask && std::fs::create_dir_all(&dir).is_ok() {
            let candidate = dir.join(&clean_name);
            std::fs::File::create(&candidate)
                .ok()
                .map(|f| (f, candidate.to_string_lossy().to_string(), Some(candidate)))
        } else {
            None
        };

        let (out_file, display_dest, cleanup_path) = if let Some(saf) = saf_file {
            saf
        } else if let Some(direct) = direct_file {
            direct
        } else {
            let app_for_dialog = app.clone();
            let suggested = clean_name.clone();
            let picked = tokio::task::spawn_blocking(move || {
                app_for_dialog
                    .dialog()
                    .file()
                    .set_file_name(&suggested)
                    .blocking_save_file()
            })
            .await
            .map_err(|e| format!("Save dialog failed: {e}"))?;

            let Some(save_fp) = picked else {
                state.downloads.lock().await.remove(&transfer_id);
                return Ok(NativeDownloadResult {
                    path: String::new(),
                    size: 0,
                    cancelled: true,
                });
            };

            let label = extract_display_name(&save_fp);
            let fs_path = convert_dialog_path(save_fp);
            let mut opts = FsOpenOptions::new();
            opts.write(true).create(true).truncate(true);
            let f = app
                .fs()
                .open(fs_path, opts)
                .map_err(|e| format!("Could not open save destination: {e}"))?;
            (f, label, None)
        };

        let started = Instant::now();
        emit_dl(0, 0, started, "active", Some("starting".to_string()));
        let resp = state
            .http
            .get(format!("{}/api/files/{}", target.base_url, file_id))
            .header(USER_AGENT, &state.user_agent)
            .header(COOKIE, &target.cookie)
            .send()
            .await
            .map_err(|e| {
                emit_dl(0, 0, started, "error", Some(e.to_string()));
                format!("Download failed: {e}")
            })?;

        if !resp.status().is_success() {
            state.downloads.lock().await.remove(&transfer_id);
            emit_dl(0, 0, started, "error", Some("Download rejected".to_string()));
            return Err(format!("Download failed (HTTP {})", resp.status()));
        }

        let expected = resp.content_length().unwrap_or(0);
        emit_dl(0, expected, started, "active", None);

        let _ = file_size;
        let mut stream = resp.bytes_stream();
        let mut loaded: u64 = 0;
        let mut last_emit = Instant::now();
        let (tx, mut rx) = mpsc::channel::<AxumBytes>(16);

        let writer_handle = tokio::task::spawn_blocking(move || -> Result<(), String> {
            let mut buf_writer = std::io::BufWriter::with_capacity(1024 * 1024, out_file);
            while let Some(chunk) = rx.blocking_recv() {
                buf_writer
                    .write_all(&chunk)
                    .map_err(|e| format!("Could not write file: {e}"))?;
            }
            buf_writer
                .flush()
                .map_err(|e| format!("Could not finish saving file: {e}"))?;
            Ok(())
        });

        let mut net_err: Option<String> = None;
        let mut was_cancelled = false;
        while let Some(chunk) = stream.next().await {
            if cancelled.load(Ordering::Relaxed) {
                was_cancelled = true;
                break;
            }
            match chunk {
                Ok(bytes) => {
                    loaded += bytes.len() as u64;
                    if tx.send(bytes).await.is_err() {
                        net_err = Some("Could not write file to storage.".to_string());
                        break;
                    }
                    if last_emit.elapsed() >= Duration::from_millis(90) {
                        emit_dl(loaded, expected.max(loaded), started, "active", None);
                        last_emit = Instant::now();
                    }
                }
                Err(e) => {
                    net_err = Some(format!("Download interrupted: {e}"));
                    break;
                }
            }
        }
        drop(tx);
        let write_res = writer_handle
            .await
            .map_err(|e| format!("Disk writer failed: {e}"))?;

        if was_cancelled {
            if let Some(ref p) = cleanup_path {
                let _ = std::fs::remove_file(p);
            }
            state.downloads.lock().await.remove(&transfer_id);
            emit_dl(loaded, expected, started, "cancelled", None);
            return Ok(NativeDownloadResult {
                path: String::new(),
                size: loaded,
                cancelled: true,
            });
        }
        if let Some(err) = net_err {
            if let Some(ref p) = cleanup_path {
                let _ = std::fs::remove_file(p);
            }
            state.downloads.lock().await.remove(&transfer_id);
            emit_dl(loaded, expected, started, "error", Some(err.clone()));
            return Err(err);
        }
        if let Err(err) = write_res {
            if let Some(ref p) = cleanup_path {
                let _ = std::fs::remove_file(p);
            }
            state.downloads.lock().await.remove(&transfer_id);
            emit_dl(loaded, expected, started, "error", Some(err.clone()));
            return Err(err);
        }

        state.downloads.lock().await.remove(&transfer_id);
        emit_dl(loaded, loaded, started, "done", None);
        return Ok(NativeDownloadResult {
            path: display_dest,
            size: loaded,
            cancelled: false,
        });
    }

    #[cfg(not(target_os = "android"))]
    {
        let _ = (&dest_uri, &dest_label);
        let ask = state.ask_every_time.load(Ordering::Relaxed);
        let dest_path = if ask {
            let app_for_dialog = app.clone();
            let suggested = clean_name.clone();
            let picked = tokio::task::spawn_blocking(move || {
                app_for_dialog
                    .dialog()
                    .file()
                    .set_file_name(&suggested)
                    .blocking_save_file()
            })
            .await
            .map_err(|e| format!("Save dialog failed: {e}"))?;

            let Some(fp) = picked else {
                state.downloads.lock().await.remove(&transfer_id);
                return Ok(NativeDownloadResult {
                    path: String::new(),
                    size: 0,
                    cancelled: true,
                });
            };
            fp.into_path()
                .map_err(|_| "Could not resolve save path.".to_string())?
        } else {
            let dir = state.storage_dir.read().await.clone();
            tokio::fs::create_dir_all(&dir)
                .await
                .map_err(|e| format!("Could not prepare download folder: {e}"))?;
            dir.join(&clean_name)
        };

        let started = Instant::now();
        let known_total = file_size.unwrap_or(0);
        if known_total >= PARALLEL_DL_THRESHOLD {
            let dest_for_alloc = dest_path.clone();
            tokio::task::spawn_blocking(move || -> std::io::Result<()> {
                let f = std::fs::File::create(&dest_for_alloc)?;
                f.set_len(known_total)?;
                Ok(())
            })
            .await
            .map_err(|e| format!("Prepare file task failed: {e}"))?
            .map_err(|e| format!("Could not allocate file: {e}"))?;

            emit_dl(0, known_total, started, "active", None);
            let streams = 4u64;
            let part_len = known_total.div_ceil(streams);
            let loaded_total = Arc::new(AtomicU64::new(0));
            let last_emit_ms = Arc::new(AtomicU64::new(0));
            let mut tasks = Vec::new();

            for part_idx in 0..streams {
                let start = part_idx * part_len;
                if start >= known_total {
                    break;
                }
                let end = ((part_idx + 1) * part_len - 1).min(known_total - 1);
                let http_c = state.http.clone();
                let ua_c = state.user_agent.clone();
                let target_c = target.clone();
                let fid_c = file_id.clone();
                let dest_c = dest_path.clone();
                let cancel_c = Arc::clone(&cancelled);
                let loaded_c = Arc::clone(&loaded_total);
                let emit_ms_c = Arc::clone(&last_emit_ms);
                let app_c = app.clone();
                let tid_c = transfer_id.clone();
                let cname_c = clean_name.clone();

                tasks.push(tokio::spawn(async move {
                    let url = if part_idx == 0 {
                        format!("{}/api/files/{}", target_c.base_url, fid_c)
                    } else {
                        format!("{}/api/files/{}?silent=1", target_c.base_url, fid_c)
                    };
                    let resp = http_c
                        .get(url)
                        .header(USER_AGENT, &ua_c)
                        .header(COOKIE, &target_c.cookie)
                        .header(RANGE, format!("bytes={start}-{end}"))
                        .send()
                        .await
                        .map_err(|e| format!("Download failed: {e}"))?;
                    if !resp.status().is_success() {
                        return Err(format!("Download failed (HTTP {})", resp.status()));
                    }

                    let (wtx, mut wrx) = mpsc::channel::<(u64, AxumBytes)>(12);
                    let writer_task = tokio::task::spawn_blocking(move || -> Result<(), String> {
                        let file = std::fs::OpenOptions::new()
                            .write(true)
                            .open(&dest_c)
                            .map_err(|e| format!("Could not open file: {e}"))?;
                        while let Some((off, chunk)) = wrx.blocking_recv() {
                            #[cfg(unix)]
                            {
                                use std::os::unix::fs::FileExt;
                                file.write_all_at(&chunk, off)
                                    .map_err(|e| format!("Disk write failed: {e}"))?;
                            }
                            #[cfg(not(unix))]
                            {
                                use std::io::Write;
                                let mut f = &file;
                                f.seek(SeekFrom::Start(off))
                                    .map_err(|e| format!("Disk seek failed: {e}"))?;
                                f.write_all(&chunk)
                                    .map_err(|e| format!("Disk write failed: {e}"))?;
                            }
                        }
                        Ok(())
                    });

                    let mut offset = start;
                    let mut stream = resp.bytes_stream();
                    while let Some(chunk) = stream.next().await {
                        if cancel_c.load(Ordering::Relaxed) {
                            break;
                        }
                        let bytes = chunk.map_err(|e| format!("Download interrupted: {e}"))?;
                        let blen = bytes.len() as u64;
                        let write_off = offset;
                        offset += blen;
                        if wtx.send((write_off, bytes)).await.is_err() {
                            return Err("Disk writer stopped.".to_string());
                        }
                        let cur = loaded_c.fetch_add(blen, Ordering::Relaxed) + blen;
                        let elapsed_ms = started.elapsed().as_millis() as u64;
                        let prev = emit_ms_c.load(Ordering::Relaxed);
                        if elapsed_ms.saturating_sub(prev) >= 90
                            && emit_ms_c
                                .compare_exchange(prev, elapsed_ms, Ordering::Relaxed, Ordering::Relaxed)
                                .is_ok()
                        {
                            let secs = (elapsed_ms as f64 / 1000.0).max(0.05);
                            let speed_bps = (cur as f64 / secs) as u64;
                            let _ = app_c.emit(
                                "native-transfer-progress",
                                NativeTransferProgress {
                                    id: tid_c.clone(),
                                    direction: "download".to_string(),
                                    server_upload_id: None,
                                    name: cname_c.clone(),
                                    loaded: cur,
                                    total: known_total,
                                    speed_bps,
                                    status: "active".to_string(),
                                    note: None,
                                },
                            );
                        }
                    }
                    drop(wtx);
                    writer_task
                        .await
                        .map_err(|e| format!("Disk writer panicked: {e}"))??;
                    Ok::<(), String>(())
                }));
            }

            let mut dl_err: Option<String> = None;
            for task in tasks {
                match task.await {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => {
                        cancelled.store(true, Ordering::Relaxed);
                        dl_err = Some(e);
                    }
                    Err(e) => {
                        cancelled.store(true, Ordering::Relaxed);
                        dl_err = Some(format!("Download task failed: {e}"));
                    }
                }
            }

            let final_loaded = loaded_total.load(Ordering::Relaxed);
            state.downloads.lock().await.remove(&transfer_id);
            if let Some(err) = dl_err {
                let _ = tokio::fs::remove_file(&dest_path).await;
                emit_dl(final_loaded, known_total, started, "error", Some(err.clone()));
                return Err(err);
            }
            if cancelled.load(Ordering::Relaxed) {
                let _ = tokio::fs::remove_file(&dest_path).await;
                emit_dl(final_loaded, known_total, started, "cancelled", None);
                return Ok(NativeDownloadResult {
                    path: String::new(),
                    size: final_loaded,
                    cancelled: true,
                });
            }
            emit_dl(known_total, known_total, started, "done", None);
            return Ok(NativeDownloadResult {
                path: dest_path.to_string_lossy().to_string(),
                size: known_total,
                cancelled: false,
            });
        }

        let resp = state
            .http
            .get(format!("{}/api/files/{}", target.base_url, file_id))
            .header(USER_AGENT, &state.user_agent)
            .header(COOKIE, &target.cookie)
            .send()
            .await
            .map_err(|e| {
                emit_dl(0, 0, started, "error", Some(e.to_string()));
                format!("Download failed: {e}")
            })?;

        if !resp.status().is_success() {
            state.downloads.lock().await.remove(&transfer_id);
            emit_dl(0, 0, started, "error", Some("Download rejected".to_string()));
            return Err(format!("Download failed (HTTP {})", resp.status()));
        }

        let expected = resp.content_length().unwrap_or(0);
        emit_dl(0, expected, started, "active", None);

        let file = tokio::fs::File::create(&dest_path)
            .await
            .map_err(|e| format!("Could not create file: {e}"))?;
        let mut writer = BufWriter::with_capacity(1024 * 1024, file);
        let mut stream = resp.bytes_stream();
        let mut loaded: u64 = 0;
        let mut last_emit = Instant::now();

        while let Some(chunk) = stream.next().await {
            if cancelled.load(Ordering::Relaxed) {
                drop(writer);
                let _ = tokio::fs::remove_file(&dest_path).await;
                state.downloads.lock().await.remove(&transfer_id);
                emit_dl(loaded, expected, started, "cancelled", None);
                return Ok(NativeDownloadResult {
                    path: String::new(),
                    size: loaded,
                    cancelled: true,
                });
            }
            let bytes = chunk.map_err(|e| {
                emit_dl(loaded, expected, started, "error", Some(e.to_string()));
                format!("Download interrupted: {e}")
            })?;
            loaded += bytes.len() as u64;
            writer.write_all(&bytes).await.map_err(|e| {
                emit_dl(loaded, expected, started, "error", Some(e.to_string()));
                format!("Disk write failed: {e}")
            })?;
            if last_emit.elapsed() >= Duration::from_millis(90) {
                emit_dl(loaded, expected.max(loaded), started, "active", None);
                last_emit = Instant::now();
            }
        }
        writer
            .flush()
            .await
            .map_err(|e| format!("Disk flush failed: {e}"))?;

        state.downloads.lock().await.remove(&transfer_id);
        emit_dl(loaded, loaded, started, "done", None);
        Ok(NativeDownloadResult {
            path: dest_path.to_string_lossy().to_string(),
            size: loaded,
            cancelled: false,
        })
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init());

    #[cfg(mobile)]
    let builder = builder.plugin(tauri_plugin_barcode_scanner::init());

    builder
        .setup(|app| {
            let settings_path = settings_file_path(app);
            let loaded_cfg = load_settings(&settings_path);
            let storage_dir = loaded_cfg
                .save_dir
                .as_ref()
                .map(PathBuf::from)
                .filter(|p| std::fs::create_dir_all(p).is_ok())
                .unwrap_or_else(|| resolve_default_storage_dir(app));
            let host_name = default_device_name();
            let local_port = Arc::new(OnceLock::new());
            let port_setter = Arc::clone(&local_port);
            let local_state = Arc::new(OnceLock::new());
            let state_setter = Arc::clone(&local_state);
            let media_proxy_port = Arc::new(OnceLock::new());
            let proxy_port_setter = Arc::clone(&media_proxy_port);
            let media_token = generate_local_token();
            let server_dir = storage_dir.clone();

            let http = reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(6))
                .pool_max_idle_per_host(8)
                .tcp_nodelay(true)
                .build()
                .expect("failed to build HTTP client");

            let http_no_redirect = reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(6))
                .redirect(reqwest::redirect::Policy::none())
                .tcp_nodelay(true)
                .build()
                .expect("failed to build no-redirect HTTP client");

            let shared_target: Arc<RwLock<Option<ConnectionTarget>>> = Arc::new(RwLock::new(None));
            let proxy_state = MediaProxyState {
                token: media_token.clone(),
                http: http.clone(),
                user_agent: app_user_agent(),
                target: Arc::clone(&shared_target),
            };

            std::thread::spawn(move || {
                let rt = match tokio::runtime::Builder::new_multi_thread()
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(_) => return,
                };

                rt.block_on(async move {
                    if let Ok(proxy_listener) =
                        tokio::net::TcpListener::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0)).await
                    {
                        if let Ok(addr) = proxy_listener.local_addr() {
                            let _ = proxy_port_setter.set(addr.port());
                        }
                        let proxy_router = AxumRouter::new()
                            .route("/media/{file_id}", get(proxy_media_file))
                            .with_state(proxy_state);
                        tokio::spawn(async move {
                            let _ = axum::serve(proxy_listener, proxy_router).await;
                        });
                    }

                    let primary = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 5331);
                    let server = match RunningServer::bind(ServerConfig {
                        bind_addr: primary,
                        storage_dir: server_dir.clone(),
                        host_name: host_name.clone(),
                        advertised_host: None,
                    })
                    .await
                    {
                        Ok(s) => s,
                        Err(_) => {
                            let fallback = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0);
                            match RunningServer::bind(ServerConfig {
                                bind_addr: fallback,
                                storage_dir: server_dir,
                                host_name,
                                advertised_host: None,
                            })
                            .await
                            {
                                Ok(s) => s,
                                Err(_) => return,
                            }
                        }
                    };

                    server.state.set_discoverable(false);
                    let _ = state_setter.set(server.state.clone());
                    let _ = port_setter.set(server.local_addr.port());
                    let _ = server.serve_until_shutdown().await;
                });
            });

            app.manage(NativeState {
                local_port,
                local_state,
                media_proxy_port,
                media_token,
                storage_dir: RwLock::new(storage_dir),
                ask_every_time: AtomicBool::new(loaded_cfg.ask_every_time),
                transfer_config: RwLock::new(loaded_cfg.transfer_config.sanitize()),
                settings_path,
                user_agent: app_user_agent(),
                platform: app_platform().to_string(),
                http,
                http_no_redirect,
                target: shared_target,
                ws_task: Mutex::new(None),
                uploads: Arc::new(Mutex::new(HashMap::new())),
                downloads: Mutex::new(HashMap::new()),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            native_get_settings,
            native_set_save_preferences,
            native_set_transfer_config,
            native_choose_save_folder,
            native_enter_host_mode,
            native_discover_hosts,
            native_connect_pin,
            native_connect_pair_url,
            native_disconnect,
            native_cancel_transfer,
            native_api_request,
            native_open_url,
            native_get_media_proxy,
            native_fetch_preview,
            native_pick_and_upload,
            native_pick_and_upload_folder,
            native_upload_local_path,
            native_download_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SoftDrop");
}
