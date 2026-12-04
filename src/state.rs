use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rand::distributions::Alphanumeric;
use rand::rngs::OsRng;
use rand::Rng;
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;

pub const MAX_CLIPS: usize = 50;
pub const MAX_CLIP_BYTES: usize = 64 * 1024;
const PIN_RATE_WINDOW: Duration = Duration::from_secs(60);
const PIN_MAX_FAILURES: usize = 8;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NetworkInterface {
    pub name: String,
    pub kind: String,
    pub label: String,
    pub ip: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedFile {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing)]
    pub stored_name: String,
    pub size: u64,
    pub mime: String,
    pub sender: String,
    pub created_at: u64,
    #[serde(default)]
    pub downloaded_by: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipItem {
    pub id: String,
    pub text: String,
    pub sender: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PeerInfo {
    pub id: String,
    pub name: String,
    pub is_host: bool,
    pub online: bool,
    pub connected_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PeerSession {
    pub id: String,
    pub session_token: String,
    pub name: String,
    pub is_host: bool,
    pub connected_at: u64,
    pub avatar: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PendingUpload {
    pub id: String,
    pub name: String,
    pub stored_name: String,
    pub total_size: u64,
    pub chunk_size: u64,
    pub sender: String,
    pub received_chunks: HashSet<u64>,
    pub streamed_bytes: u64,
    pub is_streaming: bool,
    pub started_at: u64,
    pub speed_bps: u64,
    pub updated_at: u64,
    pub icon_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PendingUploadInfo {
    pub id: String,
    pub name: String,
    pub total_size: u64,
    pub chunk_size: u64,
    pub sender: String,
    pub received_chunks: Vec<u64>,
    pub received_bytes: u64,
    pub speed_bps: u64,
    pub is_streaming: bool,
    pub age_ms: u64,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ActiveDownloadInfo {
    pub id: String,
    pub file_id: String,
    pub name: String,
    pub receiver: String,
    pub sent_bytes: u64,
    pub total_bytes: u64,
    pub speed_bps: u64,
    pub updated_at: u64,
}

impl PendingUpload {
    pub fn to_info(&self) -> PendingUploadInfo {
        let mut chunks: Vec<u64> = self.received_chunks.iter().copied().collect();
        chunks.sort_unstable();
        let received_bytes = if self.is_streaming {
            self.streamed_bytes
        } else {
            let mut sum: u64 = 0;
            for &idx in &chunks {
                let start = idx.saturating_mul(self.chunk_size);
                if start < self.total_size {
                    sum += (self.total_size - start).min(self.chunk_size);
                }
            }
            sum
        };
        let now = now_millis();
        PendingUploadInfo {
            id: self.id.clone(),
            name: self.name.clone(),
            total_size: self.total_size,
            chunk_size: self.chunk_size,
            sender: self.sender.clone(),
            received_chunks: chunks,
            received_bytes,
            speed_bps: self.speed_bps,
            is_streaming: self.is_streaming,
            age_ms: now.saturating_sub(self.updated_at),
            updated_at: self.updated_at,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PairCredentials {
    pub token: String,
    pub pin: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsEvent {
    FileAdded { file: SharedFile },
    FileUpdated { file: SharedFile },
    FileDeleted { id: String },
    FilesCleared,
    UploadUpdated { upload: PendingUploadInfo },
    UploadRemoved { id: String },
    DownloadUpdated { download: ActiveDownloadInfo },
    DownloadRemoved { id: String },
    ClipAdded { clip: ClipItem },
    ClipDeleted { id: String },
    PeersUpdated { peers: Vec<PeerInfo> },
    PairRotated,
}

struct InnerState {
    pair: PairCredentials,
    sessions: HashMap<String, PeerSession>,
    ws_counts: HashMap<String, usize>,
    files: Vec<SharedFile>,
    uploads: HashMap<String, PendingUpload>,
    downloads: HashMap<String, ActiveDownloadInfo>,
    clips: Vec<ClipItem>,
    pin_failures: VecDeque<Instant>,
}

#[derive(Clone)]
pub struct AppState {
    pub storage_dir: PathBuf,
    pub port: u16,
    pub advertised_host: Option<String>,
    pub lan_url: String,
    pub host_name: String,
    discoverable: Arc<AtomicBool>,
    inner: Arc<RwLock<InnerState>>,
    events: broadcast::Sender<WsEvent>,
}

impl AppState {
    pub fn new(
        storage_dir: PathBuf,
        port: u16,
        advertised_host: Option<String>,
        lan_url: String,
        host_name: String,
    ) -> Self {
        let mut files = load_existing_files(&storage_dir);
        files.sort_by(|a, b| b.created_at.cmp(&a.created_at));

        let (events, _) = broadcast::channel(128);
        let inner = InnerState {
            pair: generate_pair_credentials(),
            sessions: HashMap::new(),
            ws_counts: HashMap::new(),
            files,
            uploads: HashMap::new(),
            downloads: HashMap::new(),
            clips: Vec::new(),
            pin_failures: VecDeque::new(),
        };

        Self {
            storage_dir,
            port,
            advertised_host,
            lan_url,
            host_name,
            discoverable: Arc::new(AtomicBool::new(true)),
            inner: Arc::new(RwLock::new(inner)),
            events,
        }
    }

    pub fn set_discoverable(&self, active: bool) {
        self.discoverable.store(active, Ordering::Relaxed);
    }

    pub fn is_discoverable(&self) -> bool {
        self.discoverable.load(Ordering::Relaxed)
    }

    pub async fn discovery_display_name(&self) -> String {
        let guard = self.inner.read().await;
        if let Some(host_sess) = guard.sessions.values().find(|s| s.is_host) {
            let trimmed = host_sess.name.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        self.host_name.clone()
    }

    pub fn subscribe(&self) -> broadcast::Receiver<WsEvent> {
        self.events.subscribe()
    }

    pub fn broadcast(&self, event: WsEvent) {
        let _ = self.events.send(event);
    }

    pub async fn pair_credentials(&self) -> PairCredentials {
        self.inner.read().await.pair.clone()
    }

    pub async fn pair_url(&self) -> String {
        self.pair_url_for(&self.lan_url).await
    }

    pub async fn pair_url_for(&self, base_url: &str) -> String {
        let token = self.inner.read().await.pair.token.clone();
        format!("{}/pair?t={}", base_url.trim_end_matches('/'), token)
    }

    pub fn network_interfaces(&self) -> Vec<NetworkInterface> {
        let mut list = detect_network_interfaces(self.port);
        if let Some(ref custom) = self.advertised_host {
            if !list.iter().any(|item| item.ip == *custom) {
                list.insert(
                    0,
                    NetworkInterface {
                        name: "custom".to_string(),
                        kind: "other".to_string(),
                        label: "Custom".to_string(),
                        ip: custom.clone(),
                        url: format!("http://{}:{}", custom, self.port),
                    },
                );
            }
        }
        if list.is_empty() {
            list.push(NetworkInterface {
                name: "lo".to_string(),
                kind: "other".to_string(),
                label: "Local".to_string(),
                ip: "127.0.0.1".to_string(),
                url: format!("http://127.0.0.1:{}", self.port),
            });
        }
        list
    }

    pub async fn rotate_pair(&self) -> PairCredentials {
        let next = generate_pair_credentials();
        {
            let mut guard = self.inner.write().await;
            guard.pair = next.clone();
            guard.pin_failures.clear();
        }
        self.broadcast(WsEvent::PairRotated);
        next
    }

    pub async fn verify_pair_token(&self, candidate: &str) -> bool {
        let guard = self.inner.read().await;
        constant_time_eq(guard.pair.token.as_bytes(), candidate.as_bytes())
    }

    pub async fn verify_pair_pin(&self, candidate: &str) -> Result<bool, ()> {
        let cleaned: String = candidate.chars().filter(|c| c.is_ascii_digit()).collect();
        let mut guard = self.inner.write().await;
        let now = Instant::now();
        while let Some(&front) = guard.pin_failures.front() {
            if now.duration_since(front) > PIN_RATE_WINDOW {
                guard.pin_failures.pop_front();
            } else {
                break;
            }
        }
        if guard.pin_failures.len() >= PIN_MAX_FAILURES {
            return Err(());
        }
        if constant_time_eq(guard.pair.pin.as_bytes(), cleaned.as_bytes()) {
            guard.pin_failures.clear();
            Ok(true)
        } else {
            guard.pin_failures.push_back(now);
            Ok(false)
        }
    }

    pub async fn get_or_create_host_session(&self, name: String) -> PeerSession {
        {
            let guard = self.inner.read().await;
            if let Some(existing) = guard.sessions.values().find(|s| s.is_host) {
                return existing.clone();
            }
        }
        self.create_session(name, true).await
    }

    pub async fn create_session(&self, name: String, is_host: bool) -> PeerSession {
        let clean_name = sanitize_device_name(&name);
        let session = PeerSession {
            id: Uuid::new_v4().to_string(),
            session_token: random_token(32),
            name: clean_name.clone(),
            is_host,
            connected_at: now_millis(),
            avatar: None,
        };
        let peers = {
            let mut guard = self.inner.write().await;
            if is_host {
                let stale_host_ids: Vec<String> = guard
                    .sessions
                    .values()
                    .filter(|s| s.is_host)
                    .map(|s| s.id.clone())
                    .collect();
                guard.sessions.retain(|_, s| !s.is_host);
                for id in stale_host_ids {
                    guard.ws_counts.remove(&id);
                }
            } else {
                // Remove stale offline client sessions with the same name to prevent ghost duplicates
                let stale_tokens: Vec<(String, String)> = guard
                    .sessions
                    .iter()
                    .filter(|(_, s)| {
                        !s.is_host
                            && s.name == clean_name
                            && guard.ws_counts.get(&s.id).copied().unwrap_or(0) == 0
                    })
                    .map(|(tok, s)| (tok.clone(), s.id.clone()))
                    .collect();
                for (tok, id) in stale_tokens {
                    guard.sessions.remove(&tok);
                    guard.ws_counts.remove(&id);
                }
            }
            guard
                .sessions
                .insert(session.session_token.clone(), session.clone());
            collect_peers(&guard)
        };
        self.broadcast(WsEvent::PeersUpdated { peers });
        session
    }

    pub async fn remove_session_by_token(&self, session_token: &str) -> bool {
        let peers = {
            let mut guard = self.inner.write().await;
            let Some(removed) = guard.sessions.remove(session_token) else {
                return false;
            };
            guard.ws_counts.remove(&removed.id);
            collect_peers(&guard)
        };
        self.broadcast(WsEvent::PeersUpdated { peers });
        true
    }

    pub async fn get_session(&self, session_token: &str) -> Option<PeerSession> {
        self.inner.read().await.sessions.get(session_token).cloned()
    }

    pub async fn rename_session(&self, session_token: &str, new_name: &str) -> Option<PeerSession> {
        self.update_session_profile(session_token, Some(new_name), None, false)
            .await
    }

    pub async fn update_session_profile(
        &self,
        session_token: &str,
        new_name: Option<&str>,
        raw_avatar: Option<String>,
        clear_avatar: bool,
    ) -> Option<PeerSession> {
        let (updated, peers) = {
            let mut guard = self.inner.write().await;
            let session = guard.sessions.get_mut(session_token)?;
            if let Some(n) = new_name {
                if !n.trim().is_empty() {
                    session.name = sanitize_device_name(n);
                }
            }
            if clear_avatar {
                session.avatar = None;
            } else if let Some(av) = sanitize_avatar_data_url(raw_avatar) {
                session.avatar = Some(av);
            }
            let cloned = session.clone();
            let peers = collect_peers(&guard);
            (cloned, peers)
        };
        self.broadcast(WsEvent::PeersUpdated { peers });
        Some(updated)
    }

    pub async fn revoke_peer(&self, peer_id: &str) -> bool {
        let peers = {
            let mut guard = self.inner.write().await;
            let key = guard
                .sessions
                .iter()
                .find(|(_, s)| s.id == peer_id && !s.is_host)
                .map(|(k, _)| k.clone());
            let Some(token) = key else {
                return false;
            };
            guard.sessions.remove(&token);
            guard.ws_counts.remove(peer_id);
            collect_peers(&guard)
        };
        self.broadcast(WsEvent::PeersUpdated { peers });
        true
    }

    pub async fn mark_ws_connected(&self, peer_id: &str) {
        let peers = {
            let mut guard = self.inner.write().await;
            *guard.ws_counts.entry(peer_id.to_string()).or_insert(0) += 1;
            collect_peers(&guard)
        };
        self.broadcast(WsEvent::PeersUpdated { peers });
    }

    pub async fn mark_ws_disconnected(&self, peer_id: &str) {
        let peers = {
            let mut guard = self.inner.write().await;
            if let Some(count) = guard.ws_counts.get_mut(peer_id) {
                if *count <= 1 {
                    guard.ws_counts.remove(peer_id);
                } else {
                    *count -= 1;
                }
            }
            collect_peers(&guard)
        };
        self.broadcast(WsEvent::PeersUpdated { peers });
    }

    pub async fn list_peers(&self) -> Vec<PeerInfo> {
        let guard = self.inner.read().await;
        collect_peers(&guard)
    }

    pub async fn list_files(&self) -> Vec<SharedFile> {
        self.inner.read().await.files.clone()
    }

    pub async fn get_file(&self, id: &str) -> Option<SharedFile> {
        self.inner
            .read()
            .await
            .files
            .iter()
            .find(|f| f.id == id)
            .cloned()
    }

    pub async fn add_file(&self, file: SharedFile) {
        {
            let mut guard = self.inner.write().await;
            guard.files.insert(0, file.clone());
        }
        self.broadcast(WsEvent::FileAdded { file });
    }

    pub async fn set_file_icon(&self, id: &str, raw_icon: Option<String>) -> Option<SharedFile> {
        let icon = sanitize_icon_data_url(raw_icon)?;
        let updated = {
            let mut guard = self.inner.write().await;
            let file = guard.files.iter_mut().find(|f| f.id == id)?;
            file.icon_data_url = Some(icon);
            file.clone()
        };
        self.broadcast(WsEvent::FileUpdated {
            file: updated.clone(),
        });
        Some(updated)
    }

    pub async fn record_file_downloaded(&self, id: &str, receiver: &str) {
        let clean_receiver = receiver.trim();
        if clean_receiver.is_empty() {
            return;
        }
        let updated = {
            let mut guard = self.inner.write().await;
            let Some(file) = guard.files.iter_mut().find(|f| f.id == id) else {
                return;
            };
            if file.downloaded_by.iter().any(|d| d == clean_receiver) {
                return;
            }
            if file.downloaded_by.len() < 32 {
                file.downloaded_by.push(clean_receiver.to_string());
            }
            file.clone()
        };
        self.broadcast(WsEvent::FileUpdated { file: updated });
    }

    pub async fn remove_file(&self, id: &str) -> Option<SharedFile> {
        let removed = {
            let mut guard = self.inner.write().await;
            let pos = guard.files.iter().position(|f| f.id == id)?;
            Some(guard.files.remove(pos))
        };
        if let Some(ref f) = removed {
            let path = self.storage_dir.join(&f.stored_name);
            let _ = tokio::fs::remove_file(path).await;
            self.broadcast(WsEvent::FileDeleted { id: f.id.clone() });
        }
        removed
    }

    pub async fn clear_all_files(&self) -> usize {
        let removed: Vec<SharedFile> = {
            let mut guard = self.inner.write().await;
            std::mem::take(&mut guard.files)
        };
        let count = removed.len();
        for f in removed {
            let path = self.storage_dir.join(&f.stored_name);
            let _ = tokio::fs::remove_file(path).await;
        }
        if count > 0 {
            self.broadcast(WsEvent::FilesCleared);
        }
        count
    }

    pub async fn create_upload(
        &self,
        raw_name: &str,
        total_size: u64,
        chunk_size: u64,
        sender: String,
        icon_data_url: Option<String>,
    ) -> PendingUpload {
        let id = Uuid::new_v4().to_string();
        let name = sanitize_filename(raw_name);
        let stored_name = format!("{id}_{name}");
        let now = now_millis();
        let upload = PendingUpload {
            id: id.clone(),
            name,
            stored_name,
            total_size,
            chunk_size,
            sender,
            received_chunks: HashSet::new(),
            streamed_bytes: 0,
            is_streaming: false,
            started_at: now,
            speed_bps: 0,
            updated_at: now,
            icon_data_url: sanitize_icon_data_url(icon_data_url),
        };
        let info = upload.to_info();
        self.inner.write().await.uploads.insert(id, upload.clone());
        self.broadcast(WsEvent::UploadUpdated { upload: info });
        upload
    }

    pub async fn create_streaming_upload(
        &self,
        raw_name: &str,
        total_size: u64,
        sender: String,
    ) -> PendingUpload {
        let id = Uuid::new_v4().to_string();
        let name = sanitize_filename(raw_name);
        let stored_name = format!("{id}_{name}");
        let now = now_millis();
        let upload = PendingUpload {
            id: id.clone(),
            name,
            stored_name,
            total_size,
            chunk_size: total_size.max(1),
            sender,
            received_chunks: HashSet::new(),
            streamed_bytes: 0,
            is_streaming: true,
            started_at: now,
            speed_bps: 0,
            updated_at: now,
            icon_data_url: None,
        };
        let info = upload.to_info();
        self.inner.write().await.uploads.insert(id, upload.clone());
        self.broadcast(WsEvent::UploadUpdated { upload: info });
        upload
    }

    pub async fn update_streaming_upload(
        &self,
        id: &str,
        received_bytes: u64,
        total_size: u64,
        speed_bps: u64,
    ) {
        let info = {
            let mut guard = self.inner.write().await;
            let Some(up) = guard.uploads.get_mut(id) else {
                return;
            };
            up.streamed_bytes = received_bytes;
            if total_size > 0 {
                up.total_size = total_size;
            }
            up.speed_bps = speed_bps;
            up.updated_at = now_millis();
            up.to_info()
        };
        self.broadcast(WsEvent::UploadUpdated { upload: info });
    }

    pub async fn get_upload(&self, id: &str) -> Option<PendingUpload> {
        self.inner.read().await.uploads.get(id).cloned()
    }

    pub async fn list_uploads(&self) -> Vec<PendingUploadInfo> {
        let mut out: Vec<PendingUploadInfo> = self
            .inner
            .read()
            .await
            .uploads
            .values()
            .map(PendingUpload::to_info)
            .collect();
        out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        out
    }

    pub async fn mark_upload_chunk(&self, id: &str, index: u64) -> Option<PendingUploadInfo> {
        let info = {
            let mut guard = self.inner.write().await;
            let up = guard.uploads.get_mut(id)?;
            up.received_chunks.insert(index);
            let now = now_millis();
            up.updated_at = now;
            let mut info = up.to_info();
            let elapsed_ms = now.saturating_sub(up.started_at).max(100);
            up.speed_bps = info.received_bytes.saturating_mul(1000) / elapsed_ms;
            info.speed_bps = up.speed_bps;
            info
        };
        self.broadcast(WsEvent::UploadUpdated {
            upload: info.clone(),
        });
        Some(info)
    }

    pub async fn take_upload(&self, id: &str) -> Option<PendingUpload> {
        let removed = self.inner.write().await.uploads.remove(id);
        if removed.is_some() {
            self.broadcast(WsEvent::UploadRemoved { id: id.to_string() });
        }
        removed
    }

    pub async fn start_download(
        &self,
        file_id: &str,
        name: &str,
        receiver: String,
        total_bytes: u64,
    ) -> String {
        let id = Uuid::new_v4().to_string();
        let info = ActiveDownloadInfo {
            id: id.clone(),
            file_id: file_id.to_string(),
            name: name.to_string(),
            receiver,
            sent_bytes: 0,
            total_bytes,
            speed_bps: 0,
            updated_at: now_millis(),
        };
        self.inner
            .write()
            .await
            .downloads
            .insert(id.clone(), info.clone());
        self.broadcast(WsEvent::DownloadUpdated { download: info });
        id
    }

    pub async fn update_download(
        &self,
        id: &str,
        sent_bytes: u64,
        total_bytes: u64,
        speed_bps: u64,
    ) {
        let info = {
            let mut guard = self.inner.write().await;
            let Some(dl) = guard.downloads.get_mut(id) else {
                return;
            };
            dl.sent_bytes = sent_bytes;
            dl.total_bytes = total_bytes;
            dl.speed_bps = speed_bps;
            dl.updated_at = now_millis();
            dl.clone()
        };
        self.broadcast(WsEvent::DownloadUpdated { download: info });
    }

    pub async fn finish_download(&self, id: &str) {
        let removed = self.inner.write().await.downloads.remove(id);
        if removed.is_some() {
            self.broadcast(WsEvent::DownloadRemoved { id: id.to_string() });
        }
    }

    pub async fn list_downloads(&self) -> Vec<ActiveDownloadInfo> {
        let mut out: Vec<ActiveDownloadInfo> = self
            .inner
            .read()
            .await
            .downloads
            .values()
            .cloned()
            .collect();
        out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        out
    }

    pub async fn list_clips(&self) -> Vec<ClipItem> {
        self.inner.read().await.clips.clone()
    }

    pub async fn add_clip(&self, text: String, sender: String) -> ClipItem {
        let item = ClipItem {
            id: Uuid::new_v4().to_string(),
            text,
            sender,
            created_at: now_millis(),
        };
        {
            let mut guard = self.inner.write().await;
            guard.clips.insert(0, item.clone());
            if guard.clips.len() > MAX_CLIPS {
                guard.clips.truncate(MAX_CLIPS);
            }
        }
        self.broadcast(WsEvent::ClipAdded { clip: item.clone() });
        item
    }

    pub async fn remove_clip(&self, id: &str) -> bool {
        let removed = {
            let mut guard = self.inner.write().await;
            if let Some(pos) = guard.clips.iter().position(|c| c.id == id) {
                guard.clips.remove(pos);
                true
            } else {
                false
            }
        };
        if removed {
            self.broadcast(WsEvent::ClipDeleted { id: id.to_string() });
        }
        removed
    }
}

fn collect_peers(guard: &InnerState) -> Vec<PeerInfo> {
    let mut peers: Vec<PeerInfo> = guard
        .sessions
        .values()
        .map(|s| PeerInfo {
            id: s.id.clone(),
            name: s.name.clone(),
            is_host: s.is_host,
            online: guard.ws_counts.get(&s.id).copied().unwrap_or(0) > 0,
            connected_at: s.connected_at,
            avatar: s.avatar.clone(),
        })
        .collect();
    peers.sort_by(|a, b| {
        b.is_host
            .cmp(&a.is_host)
            .then_with(|| b.online.cmp(&a.online))
            .then_with(|| a.connected_at.cmp(&b.connected_at))
    });
    peers
}

fn generate_pair_credentials() -> PairCredentials {
    let token = random_token(24);
    let pin_num: u32 = OsRng.gen_range(0..1_000_000);
    let pin = format!("{:06}", pin_num);
    PairCredentials { token, pin }
}

fn random_token(len: usize) -> String {
    OsRng
        .sample_iter(&Alphanumeric)
        .take(len)
        .map(char::from)
        .collect()
}

pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn sanitize_filename(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("file");
    let cleaned: String = base
        .chars()
        .filter(|c| !c.is_control() && *c != '/' && *c != '\\' && *c != '\0')
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.');
    if trimmed.is_empty() {
        return "file".to_string();
    }
    trimmed.chars().take(180).collect()
}

pub fn sanitize_device_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(48)
        .collect();
    if cleaned.is_empty() {
        "Device".to_string()
    } else {
        cleaned
    }
}

pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn load_existing_files(dir: &PathBuf) -> Vec<SharedFile> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        let stored_name = entry.file_name().to_string_lossy().to_string();
        if stored_name.starts_with('.') {
            continue;
        }
        let (id, name) = match stored_name.split_once('_') {
            Some((prefix, rest)) if Uuid::parse_str(prefix).is_ok() && !rest.is_empty() => {
                (prefix.to_string(), rest.to_string())
            }
            _ => (Uuid::new_v4().to_string(), stored_name.clone()),
        };
        let mime = mime_guess::from_path(&name)
            .first_or_octet_stream()
            .to_string();
        let created_at = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or_else(now_millis);
        out.push(SharedFile {
            id,
            name,
            stored_name,
            size: meta.len(),
            mime,
            sender: "Host".to_string(),
            created_at,
            downloaded_by: Vec::new(),
            icon_data_url: None,
        });
    }
    out
}

pub fn sanitize_icon_data_url(raw: Option<String>) -> Option<String> {
    let s = raw?;
    let trimmed = s.trim();
    if trimmed.len() <= 32_768 && trimmed.starts_with("data:image/png;base64,") {
        Some(trimmed.to_string())
    } else {
        None
    }
}

pub fn sanitize_avatar_data_url(raw: Option<String>) -> Option<String> {
    let s = raw?;
    let trimmed = s.trim();
    let allowed = trimmed.starts_with("data:image/png;base64,")
        || trimmed.starts_with("data:image/jpeg;base64,")
        || trimmed.starts_with("data:image/webp;base64,");
    if allowed && trimmed.len() <= 32_768 {
        Some(trimmed.to_string())
    } else {
        None
    }
}

pub fn detect_network_interfaces(port: u16) -> Vec<NetworkInterface> {
    let Ok(raw) = local_ip_address::list_afinet_netifas() else {
        return Vec::new();
    };
    filter_and_sort_interfaces(raw, port)
}

pub fn filter_and_sort_interfaces(
    raw: Vec<(String, std::net::IpAddr)>,
    port: u16,
) -> Vec<NetworkInterface> {
    let mut scored: Vec<(u8, NetworkInterface)> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();

    for (name, ip) in raw {
        let std::net::IpAddr::V4(v4) = ip else {
            continue;
        };
        if v4.is_loopback() || v4.is_link_local() || v4.is_unspecified() {
            continue;
        }
        if is_ignored_interface(&name) {
            continue;
        }
        let ip_str = v4.to_string();
        if !seen.insert((name.clone(), ip_str.clone())) {
            continue;
        }
        let (priority, kind, label) = classify_interface(&name, &v4);
        scored.push((
            priority,
            NetworkInterface {
                name,
                kind: kind.to_string(),
                label: label.to_string(),
                url: format!("http://{ip_str}:{port}"),
                ip: ip_str,
            },
        ));
    }

    scored.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.name.cmp(&b.1.name))
            .then_with(|| a.1.ip.cmp(&b.1.ip))
    });
    scored.into_iter().map(|(_, item)| item).collect()
}

fn is_ignored_interface(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == "lo"
        || lower.starts_with("lo0")
        // Linux container & VM bridges
        || lower.starts_with("docker")
        || lower.starts_with("br-")
        || lower.starts_with("veth")
        || lower.starts_with("virbr")
        || lower.starts_with("podman")
        || lower.starts_with("cni")
        || lower.starts_with("flannel")
        || lower.starts_with("kube")
        || lower.starts_with("lxc")
        || lower.starts_with("incus")
        || lower.starts_with("dummy")
        // Windows virtual adapters (WSL, Hyper-V, VMware, VirtualBox, Npcap, Bluetooth, Wi-Fi Direct virtual)
        || lower.starts_with("vethernet")
        || lower.contains("wsl")
        || lower.contains("hyper-v")
        || lower.contains("default switch")
        || lower.contains("vmware")
        || lower.contains("vmnet")
        || lower.contains("virtualbox")
        || lower.contains("vbox")
        || lower.contains("npcap")
        || lower.contains("loopback")
        || lower.contains("bluetooth")
        || lower.contains("teredo")
        || lower.contains("isatap")
        || lower.starts_with("local area connection*")
        // macOS & iOS internal / cellular
        || lower.starts_with("awdl")
        || lower.starts_with("llw")
        || lower.starts_with("anpi")
        || lower.starts_with("pdp_ip")
        || lower.starts_with("ipsec")
        || lower.starts_with("gif")
        || lower.starts_with("stf")
        // Android cellular data & translation interfaces
        || lower.starts_with("rmnet")
        || lower.starts_with("v4-rmnet")
        || lower.starts_with("ccmni")
        || lower.starts_with("pdp")
        || lower.starts_with("seth_lte")
        || lower.starts_with("clat")
}

fn classify_interface(name: &str, ip: &std::net::Ipv4Addr) -> (u8, &'static str, &'static str) {
    let lower = name.to_ascii_lowercase();

    // 1. WLAN / Wi-Fi always highest priority (especially wlan0/swlan0/ap0 on phones)
    if lower.starts_with("wlan") {
        (0, "wifi", "Wi-Fi")
    } else if lower.starts_with("swlan")
        || lower.starts_with("ap0")
        || lower.starts_with("wl")
        || lower.starts_with("wifi")
        || lower.contains("wi-fi")
        || lower.contains("wireless")
        || (cfg!(any(target_os = "macos", target_os = "ios")) && lower == "en0")
    {
        (1, "wifi", "Wi-Fi")
    } else if lower.starts_with("usb")
        || lower.starts_with("rndis")
        || lower.starts_with("ncm")
        || lower.starts_with("enx")
        || lower.contains("ndis")
    {
        (2, "usb", "USB")
    } else if lower.starts_with("tailscale")
        || lower.starts_with("wg")
        || lower.starts_with("tun")
        || lower.starts_with("tap")
        || lower.starts_with("zt")
        || lower.contains("zerotier")
        || lower.starts_with("utun")
        || lower.contains("warp")
        || lower.contains("cloudflare")
        || lower.contains("openvpn")
        || lower.contains("wintun")
        || lower.contains("nordlynx")
        || lower.contains("proton")
        || lower.contains("vpn")
    {
        (4, "tunnel", "Tunnel")
    } else if lower.starts_with("eth")
        || lower.starts_with("enp")
        || lower.starts_with("eno")
        || lower.starts_with("ens")
        || lower == "en0"
        || lower.starts_with("ethernet")
        || lower.contains("ethernet")
        || lower.starts_with("local area connection")
    {
        (3, "ethernet", "Ethernet")
    } else if is_cgnat_ip(ip) {
        // Unrecognized interface name using 100.64.0.0/10 (Tailscale / overlay tunnel)
        (4, "tunnel", "Tunnel")
    } else {
        (5, "other", "Network")
    }
}

fn is_cgnat_ip(ip: &std::net::Ipv4Addr) -> bool {
    let octets = ip.octets();
    octets[0] == 100 && (octets[1] & 0b1100_0000) == 64
}

pub fn parse_device_label(user_agent: Option<&str>) -> String {
    let ua = user_agent.unwrap_or("");
    let os = if ua.contains("SoftDropApp/Android") || ua.contains("Android") {
        "Android"
    } else if ua.contains("SoftDropApp/iOS") || ua.contains("iPhone") {
        "iPhone"
    } else if ua.contains("iPad") {
        "iPad"
    } else if ua.contains("SoftDropApp/Windows") || ua.contains("Windows") {
        "Windows"
    } else if ua.contains("SoftDropApp/macOS") || ua.contains("Mac OS X") {
        "macOS"
    } else if ua.contains("SoftDropApp/Linux") || ua.contains("Linux") {
        "Linux"
    } else {
        "Device"
    };

    if ua.contains("SoftDropApp") {
        return format!("{os} (SoftDrop App)");
    }

    let browser = if ua.contains("Edg/") {
        "Edge"
    } else if ua.contains("Firefox/") {
        "Firefox"
    } else if ua.contains("Chrome/") || ua.contains("CriOS/") {
        "Chrome"
    } else if ua.contains("Safari/") {
        "Safari"
    } else {
        ""
    };

    if browser.is_empty() || os == "Device" {
        os.to_string()
    } else {
        format!("{os} ({browser})")
    }
}
