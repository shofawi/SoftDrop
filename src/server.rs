use std::io::SeekFrom;
use std::net::SocketAddr;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use axum::body::{Body, Bytes};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, DefaultBodyLimit, Multipart, Path, Query, State};
use axum::http::header::{
    ACCEPT_RANGES, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE,
    CONTENT_TYPE, COOKIE, RANGE, SET_COOKIE, USER_AGENT,
};
use axum::http::{Extensions, HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use futures_util::{SinkExt, Stream, StreamExt};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, BufWriter};
use tokio_util::io::ReaderStream;
use uuid::Uuid;

use crate::qr;
use crate::state::{
    now_millis, parse_device_label, sanitize_filename, AppState, NetworkInterface, PeerInfo,
    PeerSession, SharedFile, MAX_CLIP_BYTES,
};

const SESSION_COOKIE: &str = "softdrop_sid";

const INDEX_HTML: &str = include_str!("../web/index.html");
const STYLES_CSS: &str = include_str!("../web/styles.css");
const APP_JS: &str = include_str!("../web/app.js");
const MANIFEST_JSON: &str = include_str!("../web/manifest.webmanifest");
const ICON_PNG: &[u8] = include_bytes!("../web/icon.png");

pub fn build_router(state: AppState) -> Router {
    let upload_route = Router::new()
        .route("/api/files", post(upload_files))
        .route("/api/files/stream", post(upload_file_raw))
        .route("/api/uploads/{id}/chunk/{index}", put(upload_chunk))
        .layer(DefaultBodyLimit::disable());

    Router::new()
        .route("/", get(serve_index))
        .route("/styles.css", get(serve_css))
        .route("/app.js", get(serve_js))
        .route("/manifest.webmanifest", get(serve_manifest))
        .route("/icon.png", get(serve_icon_png))
        .route("/pair", get(pair_by_token))
        .route("/api/session", get(get_session_info))
        .route("/api/session/disconnect", post(disconnect_session))
        .route("/api/pair/pin", post(pair_by_pin))
        .route("/api/pair-info", get(get_pair_info))
        .route("/api/pair/rotate", post(rotate_pair_code))
        .route("/api/device/name", post(rename_device))
        .route("/api/device/profile", post(update_device_profile))
        .route("/api/peers", get(list_peers))
        .route("/api/peers/{id}/revoke", post(revoke_peer))
        .route("/api/files", get(list_files).delete(clear_all_files))
        .route("/api/uploads", get(list_uploads))
        .route("/api/downloads", get(list_downloads))
        .route("/api/uploads/init", post(init_chunked_upload))
        .route("/api/uploads/{id}/complete", post(complete_chunked_upload))
        .route("/api/uploads/{id}", delete(abort_chunked_upload))
        .merge(upload_route)
        .route("/api/files/{id}", get(download_file).delete(delete_file))
        .route("/api/files/{id}/icon", post(set_file_icon))
        .route("/api/clips", get(list_clips).post(create_clip))
        .route("/api/clips/{id}", delete(delete_clip))
        .route("/ws", get(ws_handler))
        .layer(middleware::from_fn(security_headers))
        .with_state(state)
}

async fn security_headers(req: axum::extract::Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("DENY"),
    );
    res
}

async fn serve_index() -> impl IntoResponse {
    (
        [
            (CONTENT_TYPE, "text/html; charset=utf-8"),
            (CACHE_CONTROL, "no-store"),
        ],
        INDEX_HTML,
    )
}

async fn serve_css() -> impl IntoResponse {
    (
        [
            (CONTENT_TYPE, "text/css; charset=utf-8"),
            (CACHE_CONTROL, "no-store"),
        ],
        STYLES_CSS,
    )
}

async fn serve_js() -> impl IntoResponse {
    (
        [
            (CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (CACHE_CONTROL, "no-store"),
        ],
        APP_JS,
    )
}

async fn serve_manifest() -> impl IntoResponse {
    (
        [(CONTENT_TYPE, "application/manifest+json; charset=utf-8")],
        MANIFEST_JSON,
    )
}

async fn serve_icon_png() -> impl IntoResponse {
    ([(CONTENT_TYPE, "image/png")], ICON_PNG)
}

#[derive(Deserialize)]
struct PairQuery {
    t: String,
}

async fn pair_by_token(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PairQuery>,
) -> Response {
    if !state.verify_pair_token(&query.t).await {
        return Redirect::to("/?pair_error=expired").into_response();
    }

    let label = parse_device_label(headers.get(USER_AGENT).and_then(|v| v.to_str().ok()));
    let session = state.create_session(label, false).await;
    let mut res = Redirect::to("/").into_response();
    attach_session_cookie(&mut res, &session.session_token);
    res
}

#[derive(Deserialize)]
struct PinPairRequest {
    pin: String,
    device_name: Option<String>,
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

fn json_error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(ErrorBody { error: message.into() })).into_response()
}

async fn pair_by_pin(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<PinPairRequest>,
) -> Response {
    match state.verify_pair_pin(&payload.pin).await {
        Ok(true) => {}
        Ok(false) => {
            return json_error(
                StatusCode::UNAUTHORIZED,
                "That PIN does not match. Check the 6-digit code shown on the host device.",
            );
        }
        Err(()) => {
            return json_error(
                StatusCode::TOO_MANY_REQUESTS,
                "Too many PIN attempts. Wait a minute or scan the QR code.",
            );
        }
    }

    let name = payload
        .device_name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| parse_device_label(headers.get(USER_AGENT).and_then(|v| v.to_str().ok())));
    let session = state.create_session(name, false).await;

    let body = SessionResponse {
        paired: true,
        host_name: state.host_name.clone(),
        lan_url: state.lan_url.clone(),
        peer: Some(PeerSummary::from(&session)),
    };
    let mut res = (StatusCode::OK, Json(body)).into_response();
    attach_session_cookie(&mut res, &session.session_token);
    res
}

#[derive(Serialize)]
struct PeerSummary {
    id: String,
    name: String,
    is_host: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    avatar: Option<String>,
}

impl From<&PeerSession> for PeerSummary {
    fn from(s: &PeerSession) -> Self {
        Self {
            id: s.id.clone(),
            name: s.name.clone(),
            is_host: s.is_host,
            avatar: s.avatar.clone(),
        }
    }
}

#[derive(Serialize)]
struct SessionResponse {
    paired: bool,
    host_name: String,
    lan_url: String,
    peer: Option<PeerSummary>,
}

async fn get_session_info(
    State(state): State<AppState>,
    extensions: Extensions,
    headers: HeaderMap,
) -> Response {
    if let Some(session) = extract_session(&state, &headers).await {
        return Json(SessionResponse {
            paired: true,
            host_name: state.host_name.clone(),
            lan_url: state.lan_url.clone(),
            peer: Some(PeerSummary::from(&session)),
        })
        .into_response();
    }

    let is_loopback = extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(addr)| addr.ip().is_loopback())
        .unwrap_or(false);

    if is_loopback {
        let host_label = format!("{} (Host)", state.host_name);
        let session = state.get_or_create_host_session(host_label).await;
        let mut res = Json(SessionResponse {
            paired: true,
            host_name: state.host_name.clone(),
            lan_url: state.lan_url.clone(),
            peer: Some(PeerSummary::from(&session)),
        })
        .into_response();
        attach_session_cookie(&mut res, &session.session_token);
        return res;
    }

    Json(SessionResponse {
        paired: false,
        host_name: state.host_name.clone(),
        lan_url: state.lan_url.clone(),
        peer: None,
    })
    .into_response()
}

async fn disconnect_session(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(token) = read_session_cookie(&headers) {
        if let Some(session) = state.get_session(&token).await {
            if !session.is_host {
                state.remove_session_by_token(&token).await;
            }
        }
    }
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize, Default)]
struct PairInfoQuery {
    ip: Option<String>,
}

#[derive(Serialize)]
struct PairInfoResponse {
    pair_url: String,
    lan_url: String,
    selected_ip: String,
    interfaces: Vec<NetworkInterface>,
    pin: String,
    qr_svg: String,
    host_name: String,
}

async fn build_pair_info(
    state: &AppState,
    requested_ip: Option<&str>,
) -> Result<PairInfoResponse, Response> {
    let creds = state.pair_credentials().await;
    let interfaces = state.network_interfaces();
    let chosen = requested_ip
        .and_then(|req| interfaces.iter().find(|iface| iface.ip == req))
        .unwrap_or(&interfaces[0]);

    let lan_url = chosen.url.clone();
    let selected_ip = chosen.ip.clone();
    let pair_url = state.pair_url_for(&lan_url).await;
    let qr_svg = qr::render_svg(&pair_url)
        .map_err(|_| json_error(StatusCode::INTERNAL_SERVER_ERROR, "Could not render QR code."))?;
    Ok(PairInfoResponse {
        pair_url,
        lan_url,
        selected_ip,
        interfaces,
        pin: creds.pin,
        qr_svg,
        host_name: state.host_name.clone(),
    })
}

async fn get_pair_info(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PairInfoQuery>,
) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    match build_pair_info(&state, query.ip.as_deref()).await {
        Ok(info) => Json(info).into_response(),
        Err(err) => err,
    }
}

async fn rotate_pair_code(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PairInfoQuery>,
) -> Response {
    let Some(session) = extract_session(&state, &headers).await else {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    };
    if !session.is_host {
        return json_error(
            StatusCode::FORBIDDEN,
            "Only the host device can generate a new pairing code.",
        );
    }
    state.rotate_pair().await;
    match build_pair_info(&state, query.ip.as_deref()).await {
        Ok(info) => Json(info).into_response(),
        Err(err) => err,
    }
}

#[derive(Deserialize)]
struct RenameDeviceRequest {
    name: String,
}

#[derive(Deserialize)]
struct UpdateProfileRequest {
    name: Option<String>,
    avatar: Option<String>,
    #[serde(default)]
    clear_avatar: bool,
}

async fn rename_device(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<RenameDeviceRequest>,
) -> Response {
    let Some(token) = read_session_cookie(&headers) else {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    };
    match state.rename_session(&token, &payload.name).await {
        Some(updated) => Json(PeerSummary::from(&updated)).into_response(),
        None => json_error(StatusCode::UNAUTHORIZED, "Session expired."),
    }
}

async fn update_device_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<UpdateProfileRequest>,
) -> Response {
    let Some(token) = read_session_cookie(&headers) else {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    };
    match state
        .update_session_profile(
            &token,
            payload.name.as_deref(),
            payload.avatar,
            payload.clear_avatar,
        )
        .await
    {
        Some(updated) => Json(PeerSummary::from(&updated)).into_response(),
        None => json_error(StatusCode::UNAUTHORIZED, "Session expired."),
    }
}

async fn list_peers(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    let peers: Vec<PeerInfo> = state.list_peers().await;
    Json(peers).into_response()
}

async fn revoke_peer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    let Some(session) = extract_session(&state, &headers).await else {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    };
    if !session.is_host {
        return json_error(
            StatusCode::FORBIDDEN,
            "Only the host device can remove paired devices.",
        );
    }
    if state.revoke_peer(&id).await {
        StatusCode::NO_CONTENT.into_response()
    } else {
        json_error(StatusCode::NOT_FOUND, "Device not found.")
    }
}

async fn list_files(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    Json(state.list_files().await).into_response()
}

async fn clear_all_files(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    let removed = state.clear_all_files().await;
    Json(serde_json::json!({ "removed": removed })).into_response()
}

async fn upload_files(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    let Some(session) = extract_session(&state, &headers).await else {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    };

    let mut uploaded: Vec<SharedFile> = Vec::new();

    while let Ok(Some(mut field)) = multipart.next_field().await {
        let raw_name = match field.file_name() {
            Some(name) => name.to_string(),
            None => continue,
        };
        let clean_name = sanitize_filename(&raw_name);
        let id = Uuid::new_v4().to_string();
        let stored_name = format!("{id}_{clean_name}");
        let dest_path = state.storage_dir.join(&stored_name);

        let file = match tokio::fs::File::create(&dest_path).await {
            Ok(f) => f,
            Err(_) => {
                return json_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Could not create file on host storage.",
                );
            }
        };
        let mut writer = BufWriter::with_capacity(1024 * 1024, file);

        let mut total_bytes: u64 = 0;
        let mut write_failed = false;

        loop {
            match field.chunk().await {
                Ok(Some(chunk)) => {
                    total_bytes += chunk.len() as u64;
                    if writer.write_all(&chunk).await.is_err() {
                        write_failed = true;
                        break;
                    }
                }
                Ok(None) => break,
                Err(_) => {
                    write_failed = true;
                    break;
                }
            }
        }

        if write_failed || writer.flush().await.is_err() {
            drop(writer);
            let _ = tokio::fs::remove_file(&dest_path).await;
            return json_error(
                StatusCode::BAD_REQUEST,
                "Upload interrupted before finishing. Try sending the file again.",
            );
        }

        let mime = mime_guess::from_path(&clean_name)
            .first_or_octet_stream()
            .to_string();

        let shared = SharedFile {
            id,
            name: clean_name,
            stored_name,
            size: total_bytes,
            mime,
            sender: session.name.clone(),
            created_at: now_millis(),
            downloaded_by: Vec::new(),
            icon_data_url: None,
        };
        state.add_file(shared.clone()).await;
        uploaded.push(shared);
    }

    if uploaded.is_empty() {
        return json_error(StatusCode::BAD_REQUEST, "No file received in upload.");
    }

    (StatusCode::CREATED, Json(uploaded)).into_response()
}

#[derive(Deserialize)]
struct RawUploadQuery {
    name: String,
}

async fn upload_file_raw(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<RawUploadQuery>,
    body: Body,
) -> Response {
    let Some(session) = extract_session(&state, &headers).await else {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    };

    let clean_name = sanitize_filename(&query.name);
    let id = Uuid::new_v4().to_string();
    let stored_name = format!("{id}_{clean_name}");
    let dest_path = state.storage_dir.join(&stored_name);

    let expected_size = headers
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);

    let tracked = state
        .create_streaming_upload(&clean_name, expected_size, session.name.clone())
        .await;

    let file = match tokio::fs::File::create(&dest_path).await {
        Ok(f) => f,
        Err(_) => {
            let _ = state.take_upload(&tracked.id).await;
            return json_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not create file on host storage.",
            );
        }
    };
    let mut writer = BufWriter::with_capacity(1024 * 1024, file);

    let mut total_bytes: u64 = 0;
    let started = Instant::now();
    let mut last_emit = Instant::now();
    let mut stream = body.into_data_stream();

    while let Some(next) = stream.next().await {
        match next {
            Ok(chunk) => {
                total_bytes += chunk.len() as u64;
                if writer.write_all(&chunk).await.is_err() {
                    drop(writer);
                    let _ = tokio::fs::remove_file(&dest_path).await;
                    let _ = state.take_upload(&tracked.id).await;
                    return json_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Disk write failed during upload.",
                    );
                }
                if last_emit.elapsed() >= Duration::from_millis(140) {
                    if state.get_upload(&tracked.id).await.is_none() {
                        drop(writer);
                        let _ = tokio::fs::remove_file(&dest_path).await;
                        return json_error(StatusCode::GONE, "Upload cancelled by host.");
                    }
                    let elapsed = started.elapsed().as_secs_f64().max(0.05);
                    let speed_bps = (total_bytes as f64 / elapsed) as u64;
                    state
                        .update_streaming_upload(
                            &tracked.id,
                            total_bytes,
                            expected_size.max(total_bytes),
                            speed_bps,
                        )
                        .await;
                    last_emit = Instant::now();
                }
            }
            Err(_) => {
                drop(writer);
                let _ = tokio::fs::remove_file(&dest_path).await;
                let _ = state.take_upload(&tracked.id).await;
                return json_error(
                    StatusCode::BAD_REQUEST,
                    "Upload interrupted before finishing. Try sending the file again.",
                );
            }
        }
    }

    if writer.flush().await.is_err() {
        drop(writer);
        let _ = tokio::fs::remove_file(&dest_path).await;
        let _ = state.take_upload(&tracked.id).await;
        return json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not finalize uploaded file.",
        );
    }

    let _ = state.take_upload(&tracked.id).await;

    let mime = mime_guess::from_path(&clean_name)
        .first_or_octet_stream()
        .to_string();

    let shared = SharedFile {
        id,
        name: clean_name,
        stored_name,
        size: total_bytes,
        mime,
        sender: session.name,
        created_at: now_millis(),
        downloaded_by: Vec::new(),
        icon_data_url: None,
    };
    state.add_file(shared.clone()).await;

    (StatusCode::CREATED, Json(vec![shared])).into_response()
}

async fn list_uploads(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    Json(state.list_uploads().await).into_response()
}

async fn list_downloads(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    Json(state.list_downloads().await).into_response()
}

#[derive(Deserialize)]
struct InitUploadRequest {
    name: String,
    size: u64,
    chunk_size: Option<u64>,
    icon_data_url: Option<String>,
}

#[derive(Serialize)]
struct InitUploadResponse {
    id: String,
    chunk_size: u64,
    received_chunks: Vec<u64>,
}

async fn init_chunked_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<InitUploadRequest>,
) -> Response {
    let Some(session) = extract_session(&state, &headers).await else {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    };

    let clean_name = sanitize_filename(&payload.name);
    // Resume matching pending upload automatically if same name + size exists
    for existing in state.list_uploads().await {
        if !existing.is_streaming && existing.name == clean_name && existing.total_size == payload.size {
            let part_path = state.storage_dir.join(format!(".part_{}", existing.id));
            if tokio::fs::metadata(&part_path).await.is_ok() {
                return (
                    StatusCode::OK,
                    Json(InitUploadResponse {
                        id: existing.id,
                        chunk_size: existing.chunk_size,
                        received_chunks: existing.received_chunks,
                    }),
                )
                    .into_response();
            }
        }
    }

    let chunk_size = payload
        .chunk_size
        .unwrap_or(4 * 1024 * 1024)
        .clamp(256 * 1024, 16 * 1024 * 1024);

    let upload = state
        .create_upload(
            &payload.name,
            payload.size,
            chunk_size,
            session.name,
            payload.icon_data_url,
        )
        .await;
    let part_path = state.storage_dir.join(format!(".part_{}", upload.id));

    let created = tokio::fs::File::create(&part_path).await;
    let Ok(file) = created else {
        let _ = state.take_upload(&upload.id).await;
        return json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not prepare storage for upload.",
        );
    };
    if file.set_len(payload.size).await.is_err() {
        drop(file);
        let _ = tokio::fs::remove_file(&part_path).await;
        let _ = state.take_upload(&upload.id).await;
        return json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Not enough disk space for this file.",
        );
    }

    (
        StatusCode::CREATED,
        Json(InitUploadResponse {
            id: upload.id,
            chunk_size: upload.chunk_size,
            received_chunks: Vec::new(),
        }),
    )
        .into_response()
}

async fn upload_chunk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, index)): Path<(String, u64)>,
    body: Body,
) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    let Some(upload) = state.get_upload(&id).await else {
        return json_error(StatusCode::NOT_FOUND, "Upload session not found.");
    };

    let Some(offset) = index.checked_mul(upload.chunk_size) else {
        return json_error(StatusCode::BAD_REQUEST, "Chunk index overflow.");
    };
    if offset > upload.total_size || (upload.total_size > 0 && offset == upload.total_size) {
        return json_error(StatusCode::BAD_REQUEST, "Chunk offset out of range.");
    }
    let max_len = (upload.total_size - offset).min(upload.chunk_size);

    let part_path = state.storage_dir.join(format!(".part_{}", upload.id));
    let expected_len = max_len as usize;
    let mut buf = Vec::with_capacity(expected_len);
    let mut stream = body.into_data_stream();

    while let Some(next) = stream.next().await {
        match next {
            Ok(chunk) => {
                if buf.len().saturating_add(chunk.len()) > expected_len {
                    return json_error(StatusCode::BAD_REQUEST, "Chunk exceeds expected size.");
                }
                buf.extend_from_slice(&chunk);
            }
            Err(_) => {
                return json_error(StatusCode::BAD_REQUEST, "Chunk transfer interrupted.");
            }
        }
    }

    if buf.len() != expected_len {
        return json_error(StatusCode::BAD_REQUEST, "Incomplete chunk received.");
    }

    if state.get_upload(&id).await.is_none() {
        return json_error(StatusCode::NOT_FOUND, "Upload session not found.");
    }

    let write_res = tokio::task::spawn_blocking(move || -> std::io::Result<()> {
        let file = std::fs::OpenOptions::new().write(true).open(&part_path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            file.write_all_at(&buf, offset)?;
        }
        #[cfg(not(unix))]
        {
            use std::io::{Seek, Write};
            let mut file = file;
            file.seek(SeekFrom::Start(offset))?;
            file.write_all(&buf)?;
        }
        Ok(())
    })
    .await;

    match write_res {
        Ok(Ok(())) => {}
        Ok(Err(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            return json_error(StatusCode::NOT_FOUND, "Upload file missing.");
        }
        _ => {
            return json_error(StatusCode::INTERNAL_SERVER_ERROR, "Disk write failed.");
        }
    }

    if state.mark_upload_chunk(&upload.id, index).await.is_none() {
        return json_error(StatusCode::NOT_FOUND, "Upload session not found.");
    }
    StatusCode::NO_CONTENT.into_response()
}

async fn complete_chunked_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    let Some(upload) = state.get_upload(&id).await else {
        return json_error(StatusCode::NOT_FOUND, "Upload session not found.");
    };

    let expected_chunks = if upload.total_size == 0 {
        0
    } else {
        upload.total_size.div_ceil(upload.chunk_size)
    };
    if (upload.received_chunks.len() as u64) < expected_chunks {
        return json_error(
            StatusCode::CONFLICT,
            "Some file chunks are still missing. Resume the upload to finish.",
        );
    }

    let Some(upload) = state.take_upload(&id).await else {
        return json_error(StatusCode::NOT_FOUND, "Upload session not found.");
    };

    let part_path = state.storage_dir.join(format!(".part_{}", upload.id));
    let dest_path = state.storage_dir.join(&upload.stored_name);

    if tokio::fs::rename(&part_path, &dest_path).await.is_err() {
        let _ = tokio::fs::remove_file(&part_path).await;
        return json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not finalize uploaded file.",
        );
    }

    let mime = mime_guess::from_path(&upload.name)
        .first_or_octet_stream()
        .to_string();

    let shared = SharedFile {
        id: upload.id,
        name: upload.name,
        stored_name: upload.stored_name,
        size: upload.total_size,
        mime,
        sender: upload.sender,
        created_at: now_millis(),
        downloaded_by: Vec::new(),
        icon_data_url: upload.icon_data_url,
    };
    state.add_file(shared.clone()).await;

    (StatusCode::CREATED, Json(vec![shared])).into_response()
}

async fn abort_chunked_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    if let Some(upload) = state.take_upload(&id).await {
        let part_path = state.storage_dir.join(format!(".part_{}", upload.id));
        let _ = tokio::fs::remove_file(part_path).await;
    }
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize)]
struct SetFileIconRequest {
    icon_data_url: String,
}

async fn set_file_icon(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(payload): Json<SetFileIconRequest>,
) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    match state.set_file_icon(&id, Some(payload.icon_data_url)).await {
        Some(updated) => Json(updated).into_response(),
        None => json_error(StatusCode::BAD_REQUEST, "Invalid file or icon."),
    }
}

#[derive(Deserialize)]
struct DownloadQuery {
    inline: Option<u8>,
    silent: Option<u8>,
}

struct TrackedDownloadStream<S> {
    inner: S,
    state: AppState,
    download_id: Option<String>,
    file_id: String,
    receiver: String,
    sent_bytes: u64,
    total_bytes: u64,
    completed: bool,
    started: Instant,
    last_emit: Instant,
}

impl<S> TrackedDownloadStream<S> {
    fn new(
        inner: S,
        state: AppState,
        download_id: String,
        file_id: String,
        receiver: String,
        total_bytes: u64,
    ) -> Self {
        Self {
            inner,
            state,
            download_id: Some(download_id),
            file_id,
            receiver,
            sent_bytes: 0,
            total_bytes,
            completed: false,
            started: Instant::now(),
            last_emit: Instant::now(),
        }
    }

    fn finish(&mut self, mark_completed: bool) {
        if mark_completed {
            self.completed = true;
        }
        if let Some(id) = self.download_id.take() {
            let st = self.state.clone();
            let completed = self.completed || (self.total_bytes > 0 && self.sent_bytes >= self.total_bytes);
            let file_id = self.file_id.clone();
            let receiver = self.receiver.clone();
            tokio::spawn(async move {
                st.finish_download(&id).await;
                if completed {
                    st.record_file_downloaded(&file_id, &receiver).await;
                }
            });
        }
    }
}

impl<S> Stream for TrackedDownloadStream<S>
where
    S: Stream<Item = Result<Bytes, std::io::Error>> + Unpin,
{
    type Item = Result<Bytes, std::io::Error>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match Pin::new(&mut self.inner).poll_next(cx) {
            Poll::Ready(Some(Ok(bytes))) => {
                self.sent_bytes += bytes.len() as u64;
                if self.last_emit.elapsed() >= Duration::from_millis(180) {
                    self.last_emit = Instant::now();
                    if let Some(id) = self.download_id.clone() {
                        let st = self.state.clone();
                        let sent = self.sent_bytes;
                        let total = self.total_bytes.max(sent);
                        let elapsed = self.started.elapsed().as_secs_f64().max(0.05);
                        let speed = (sent as f64 / elapsed) as u64;
                        tokio::spawn(async move {
                            st.update_download(&id, sent, total, speed).await;
                        });
                    }
                }
                Poll::Ready(Some(Ok(bytes)))
            }
            Poll::Ready(Some(Err(e))) => {
                self.finish(false);
                Poll::Ready(Some(Err(e)))
            }
            Poll::Ready(None) => {
                self.finish(true);
                Poll::Ready(None)
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

impl<S> Drop for TrackedDownloadStream<S> {
    fn drop(&mut self) {
        self.finish(false);
    }
}

async fn download_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(query): Query<DownloadQuery>,
) -> Response {
    let Some(session) = extract_session(&state, &headers).await else {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    };

    let Some(meta) = state.get_file(&id).await else {
        return json_error(StatusCode::NOT_FOUND, "File not found.");
    };

    let path = state.storage_dir.join(&meta.stored_name);
    let mut file = match tokio::fs::File::open(&path).await {
        Ok(f) => f,
        Err(_) => return json_error(StatusCode::NOT_FOUND, "File is no longer on disk."),
    };

    let wants_inline = query.inline == Some(1) && is_safe_inline_mime(&meta.mime);
    let disposition_kind = if wants_inline { "inline" } else { "attachment" };
    let disposition = content_disposition_header(disposition_kind, &meta.name);

    let total = meta.size;
    if let Some(range_val) = headers.get(RANGE).and_then(|v| v.to_str().ok()) {
        match parse_single_range(range_val, total) {
            Some((start, end)) => {
                if file.seek(SeekFrom::Start(start)).await.is_err() {
                    return json_error(StatusCode::INTERNAL_SERVER_ERROR, "Could not seek file.");
                }
                let len = end - start + 1;
                let stream = ReaderStream::with_capacity(file.take(len), 512 * 1024);
                let skip_track = wants_inline || query.silent == Some(1);
                let body = if skip_track {
                    Body::from_stream(stream)
                } else {
                    let dl_id = state
                        .start_download(&meta.id, &meta.name, session.name.clone(), len)
                        .await;
                    Body::from_stream(TrackedDownloadStream::new(
                        stream,
                        state.clone(),
                        dl_id,
                        meta.id.clone(),
                        session.name.clone(),
                        len,
                    ))
                };
                let mut res = Response::new(body);
                *res.status_mut() = StatusCode::PARTIAL_CONTENT;
                let resp_headers = res.headers_mut();
                resp_headers.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
                if let Ok(ct) = HeaderValue::from_str(&meta.mime) {
                    resp_headers.insert(CONTENT_TYPE, ct);
                }
                if let Ok(cd) = HeaderValue::from_str(&disposition) {
                    resp_headers.insert(CONTENT_DISPOSITION, cd);
                }
                if let Ok(cr) = HeaderValue::from_str(&format!("bytes {start}-{end}/{total}")) {
                    resp_headers.insert(CONTENT_RANGE, cr);
                }
                if let Ok(cl) = HeaderValue::from_str(&len.to_string()) {
                    resp_headers.insert(CONTENT_LENGTH, cl);
                }
                if wants_inline {
                    resp_headers.insert(
                        CACHE_CONTROL,
                        HeaderValue::from_static("private, max-age=3600"),
                    );
                }
                return res;
            }
            None => {
                let mut res = StatusCode::RANGE_NOT_SATISFIABLE.into_response();
                if let Ok(cr) = HeaderValue::from_str(&format!("bytes */{total}")) {
                    res.headers_mut().insert(CONTENT_RANGE, cr);
                }
                return res;
            }
        }
    }

    let stream = ReaderStream::with_capacity(file, 512 * 1024);
    let body = if wants_inline {
        Body::from_stream(stream)
    } else {
        let dl_id = state
            .start_download(&meta.id, &meta.name, session.name.clone(), total)
            .await;
        Body::from_stream(TrackedDownloadStream::new(
            stream,
            state.clone(),
            dl_id,
            meta.id.clone(),
            session.name.clone(),
            total,
        ))
    };

    let mut res = Response::new(body);
    let resp_headers = res.headers_mut();
    resp_headers.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    if let Ok(ct) = HeaderValue::from_str(&meta.mime) {
        resp_headers.insert(CONTENT_TYPE, ct);
    }
    if let Ok(cd) = HeaderValue::from_str(&disposition) {
        resp_headers.insert(CONTENT_DISPOSITION, cd);
    }
    if let Ok(cl) = HeaderValue::from_str(&total.to_string()) {
        resp_headers.insert(CONTENT_LENGTH, cl);
    }
    if wants_inline {
        resp_headers.insert(
            CACHE_CONTROL,
            HeaderValue::from_static("private, max-age=3600"),
        );
    }
    res
}

fn parse_single_range(header: &str, total: u64) -> Option<(u64, u64)> {
    if total == 0 {
        return None;
    }
    let spec = header.trim().strip_prefix("bytes=")?;
    if spec.contains(',') {
        return None;
    }
    let (start_str, end_str) = spec.split_once('-')?;
    if start_str.is_empty() {
        let suffix: u64 = end_str.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = total.saturating_sub(suffix);
        return Some((start, total - 1));
    }
    let start: u64 = start_str.parse().ok()?;
    if start >= total {
        return None;
    }
    let end = if end_str.is_empty() {
        total - 1
    } else {
        end_str.parse::<u64>().ok()?.min(total - 1)
    };
    if start > end {
        return None;
    }
    Some((start, end))
}

async fn delete_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    if state.remove_file(&id).await.is_some() {
        StatusCode::NO_CONTENT.into_response()
    } else {
        json_error(StatusCode::NOT_FOUND, "File not found.")
    }
}

async fn list_clips(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    Json(state.list_clips().await).into_response()
}

#[derive(Deserialize)]
struct CreateClipRequest {
    text: String,
}

async fn create_clip(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateClipRequest>,
) -> Response {
    let Some(session) = extract_session(&state, &headers).await else {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    };

    let trimmed = payload.text.trim();
    if trimmed.is_empty() {
        return json_error(StatusCode::BAD_REQUEST, "Clipboard note cannot be empty.");
    }
    if trimmed.len() > MAX_CLIP_BYTES {
        return json_error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Clipboard note is too long (64 KB limit). Send it as a file instead.",
        );
    }

    let item = state.add_clip(trimmed.to_string(), session.name).await;
    (StatusCode::CREATED, Json(item)).into_response()
}

async fn delete_clip(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Response {
    if extract_session(&state, &headers).await.is_none() {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    }
    if state.remove_clip(&id).await {
        StatusCode::NO_CONTENT.into_response()
    } else {
        json_error(StatusCode::NOT_FOUND, "Clipboard note not found.")
    }
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let Some(session) = extract_session(&state, &headers).await else {
        return json_error(StatusCode::UNAUTHORIZED, "Pair this device first.");
    };
    ws.on_upgrade(move |socket| handle_ws(socket, state, session))
}

async fn handle_ws(socket: WebSocket, state: AppState, session: PeerSession) {
    state.mark_ws_connected(&session.id).await;
    let mut rx = state.subscribe();
    let (mut sender, mut receiver) = socket.split();

    let mut send_task = tokio::spawn(async move {
        let mut ping_interval = tokio::time::interval(Duration::from_secs(15));
        ping_interval.tick().await;
        loop {
            tokio::select! {
                ev = rx.recv() => {
                    match ev {
                        Ok(event) => {
                            if let Ok(json) = serde_json::to_string(&event) {
                                if sender.send(Message::Text(json.into())).await.is_err() {
                                    break;
                                }
                            }
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                    }
                }
                _ = ping_interval.tick() => {
                    if sender.send(Message::Ping(Vec::new().into())).await.is_err() {
                        break;
                    }
                }
            }
        }
    });

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if matches!(msg, Message::Close(_)) {
                break;
            }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    state.mark_ws_disconnected(&session.id).await;
}

fn attach_session_cookie(res: &mut Response, token: &str) {
    let cookie = format!("{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age=86400");
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        res.headers_mut().append(SET_COOKIE, val);
    }
}

fn read_session_cookie(headers: &HeaderMap) -> Option<String> {
    for val in headers.get_all(COOKIE) {
        let Ok(raw) = val.to_str() else { continue };
        for part in raw.split(';') {
            let trimmed = part.trim();
            if let Some(rest) = trimmed.strip_prefix(&format!("{SESSION_COOKIE}=")) {
                if !rest.is_empty() {
                    return Some(rest.to_string());
                }
            }
        }
    }
    None
}

async fn extract_session(state: &AppState, headers: &HeaderMap) -> Option<PeerSession> {
    let token = read_session_cookie(headers)?;
    state.get_session(&token).await
}

fn is_safe_inline_mime(mime: &str) -> bool {
    matches!(
        mime,
        "image/png"
            | "image/jpeg"
            | "image/webp"
            | "image/gif"
            | "image/avif"
            | "application/pdf"
            | "text/plain"
    ) || mime.starts_with("audio/")
        || mime.starts_with("video/")
}

fn content_disposition_header(kind: &str, filename: &str) -> String {
    let ascii_fallback: String = filename
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let encoded = percent_encode_rfc5987(filename);
    format!("{kind}; filename=\"{ascii_fallback}\"; filename*=UTF-8''{encoded}")
}

fn percent_encode_rfc5987(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        let is_unreserved = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'!' | b'#' | b'$' | b'&' | b'+' | b'-' | b'.' | b'^' | b'_' | b'`' | b'|' | b'~'
            );
        if is_unreserved {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}
