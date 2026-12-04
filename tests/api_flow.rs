use std::net::{IpAddr, Ipv4Addr};

use axum::body::Body;
use axum::http::header::{
    ACCEPT_RANGES, CONTENT_DISPOSITION, CONTENT_RANGE, CONTENT_TYPE, COOKIE, LOCATION, RANGE,
    SET_COOKIE,
};
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use softdrop::server::build_router;
use softdrop::state::{
    filter_and_sort_interfaces, parse_device_label, sanitize_filename, AppState,
};
use tower::ServiceExt;

fn temp_state() -> (AppState, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("softdrop-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let state = AppState::new(
        dir.clone(),
        5331,
        Some("192.168.1.50".to_string()),
        "http://192.168.1.50:5331".to_string(),
        "TestHost".to_string(),
    );
    (state, dir)
}

fn extract_cookie(res: &axum::response::Response) -> String {
    let raw = res
        .headers()
        .get(SET_COOKIE)
        .expect("missing Set-Cookie header")
        .to_str()
        .unwrap();
    raw.split(';').next().unwrap().to_string()
}

#[tokio::test]
async fn unpaired_client_is_blocked_from_apis() {
    let (state, dir) = temp_state();
    let app = build_router(state);

    for path in ["/api/files", "/api/clips", "/api/pair-info", "/api/peers"] {
        let res = app
            .clone()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "path: {path}");
    }

    let icon_res = app
        .clone()
        .oneshot(Request::builder().uri("/icon.png").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(icon_res.status(), StatusCode::OK);
    assert_eq!(icon_res.headers().get(CONTENT_TYPE).unwrap(), "image/png");

    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn qr_pair_and_file_clipboard_roundtrip() {
    let (state, dir) = temp_state();
    let creds = state.pair_credentials().await;
    let app = build_router(state.clone());

    // Invalid QR token redirects with error
    let bad = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/pair?t=wrongtoken")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        bad.headers().get(LOCATION).unwrap().to_str().unwrap(),
        "/?pair_error=expired"
    );

    // Valid QR token pairs and sets cookie
    let paired = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/pair?t={}", creds.token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(paired.status(), StatusCode::SEE_OTHER);
    let cookie = extract_cookie(&paired);

    // Fetch QR pair info
    let info_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/pair-info")
                .header(COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(info_res.status(), StatusCode::OK);
    let info_bytes = info_res.into_body().collect().await.unwrap().to_bytes();
    let info_json: Value = serde_json::from_slice(&info_bytes).unwrap();
    let qr_svg = info_json["qr_svg"].as_str().unwrap();
    assert!(qr_svg.starts_with("<svg"), "expected inline svg, got: {qr_svg}");

    // Upload a file via multipart with path traversal attempt
    let boundary = "----softdropboundary";
    let body_str = format!(
        "--{boundary}\r\n\
         Content-Disposition: form-data; name=\"file\"; filename=\"../../report.html\"\r\n\
         Content-Type: text/html\r\n\r\n\
         <h1>hello</h1>\r\n\
         --{boundary}--\r\n"
    );
    let upload_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/files")
                .header(COOKIE, &cookie)
                .header(
                    CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body_str))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(upload_res.status(), StatusCode::CREATED);
    let up_bytes = upload_res.into_body().collect().await.unwrap().to_bytes();
    let up_json: Value = serde_json::from_slice(&up_bytes).unwrap();
    let file_id = up_json[0]["id"].as_str().unwrap().to_string();
    assert_eq!(up_json[0]["name"].as_str().unwrap(), "report.html");

    // Inline request for HTML must be forced to attachment to prevent XSS
    let dl_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/files/{file_id}?inline=1"))
                .header(COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(dl_res.status(), StatusCode::OK);
    let cd = dl_res
        .headers()
        .get(CONTENT_DISPOSITION)
        .unwrap()
        .to_str()
        .unwrap();
    assert!(cd.starts_with("attachment;"));
    let dl_body = dl_res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&dl_body[..], b"<h1>hello</h1>");

    // Delete file
    let del_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::DELETE)
                .uri(format!("/api/files/{file_id}"))
                .header(COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(del_res.status(), StatusCode::NO_CONTENT);

    // Raw binary streaming upload
    let raw_payload = vec![42u8; 256 * 1024];
    let raw_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/files/stream?name=video%20clip.bin")
                .header(COOKIE, &cookie)
                .header(CONTENT_TYPE, "application/octet-stream")
                .body(Body::from(raw_payload.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(raw_res.status(), StatusCode::CREATED);
    let raw_bytes = raw_res.into_body().collect().await.unwrap().to_bytes();
    let raw_json: Value = serde_json::from_slice(&raw_bytes).unwrap();
    assert_eq!(raw_json[0]["name"].as_str().unwrap(), "video clip.bin");
    assert_eq!(raw_json[0]["size"].as_u64().unwrap(), raw_payload.len() as u64);

    // Clipboard create and delete
    let clip_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/clips")
                .header(COOKIE, &cookie)
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"text":"https://example.com"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(clip_res.status(), StatusCode::CREATED);
    let clip_bytes = clip_res.into_body().collect().await.unwrap().to_bytes();
    let clip_json: Value = serde_json::from_slice(&clip_bytes).unwrap();
    let clip_id = clip_json["id"].as_str().unwrap();

    let clip_del = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::DELETE)
                .uri(format!("/api/clips/{clip_id}"))
                .header(COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(clip_del.status(), StatusCode::NO_CONTENT);

    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn pin_pairing_and_rate_limit() {
    let (state, dir) = temp_state();
    let app = build_router(state.clone());

    for _ in 0..8 {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/pair/pin")
                    .header(CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"pin":"000000"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        // Either 401 (almost certain) or 200 if random PIN happened to be 000000
        if res.status() == StatusCode::OK {
            let _ = std::fs::remove_dir_all(dir);
            return;
        }
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    let blocked = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/pair/pin")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"pin":"000000"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn filename_sanitization_strips_traversal() {
    assert_eq!(sanitize_filename("../../etc/passwd"), "passwd");
    assert_eq!(sanitize_filename("..\\..\\secret.txt"), "secret.txt");
    assert_eq!(sanitize_filename("...hidden"), "hidden");
    assert_eq!(sanitize_filename("   "), "file");
}

#[test]
fn multi_network_interfaces_prioritize_wifi_and_filter_virtuals() {
    let raw = vec![
        ("docker0".to_string(), IpAddr::V4(Ipv4Addr::new(172, 17, 0, 1))),
        ("br-12345".to_string(), IpAddr::V4(Ipv4Addr::new(172, 18, 0, 1))),
        ("veth99".to_string(), IpAddr::V4(Ipv4Addr::new(10, 244, 0, 5))),
        ("rmnet_data0".to_string(), IpAddr::V4(Ipv4Addr::new(10, 10, 10, 2))),
        ("lo".to_string(), IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))),
        ("tailscale0".to_string(), IpAddr::V4(Ipv4Addr::new(100, 64, 0, 8))),
        ("enp3s0".to_string(), IpAddr::V4(Ipv4Addr::new(192, 168, 10, 4))),
        ("usb0".to_string(), IpAddr::V4(Ipv4Addr::new(192, 168, 42, 10))),
        ("wlan0".to_string(), IpAddr::V4(Ipv4Addr::new(192, 168, 1, 17))),
    ];

    let sorted = filter_and_sort_interfaces(raw, 5331);
    let names: Vec<&str> = sorted.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, vec!["wlan0", "usb0", "enp3s0", "tailscale0"]);
    assert_eq!(sorted[0].kind, "wifi");
    assert_eq!(sorted[1].kind, "usb");
    assert_eq!(sorted[2].kind, "ethernet");
    assert_eq!(sorted[3].kind, "tunnel");
    assert_eq!(sorted[0].url, "http://192.168.1.17:5331");
}

#[test]
fn cross_os_filters_windows_android_macos_ios_virtuals_and_prioritizes_wlan() {
    let raw = vec![
        ("vEthernet (WSL)".to_string(), IpAddr::V4(Ipv4Addr::new(172, 20, 0, 1))),
        ("VMware Network Adapter VMnet8".to_string(), IpAddr::V4(Ipv4Addr::new(192, 168, 80, 1))),
        ("VirtualBox Host-Only Network".to_string(), IpAddr::V4(Ipv4Addr::new(192, 168, 56, 1))),
        ("Bluetooth Network Connection".to_string(), IpAddr::V4(Ipv4Addr::new(169, 254, 10, 2))),
        ("awdl0".to_string(), IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1))),
        ("pdp_ip0".to_string(), IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2))),
        ("seth_lte0".to_string(), IpAddr::V4(Ipv4Addr::new(10, 0, 0, 3))),
        ("CloudflareWARP".to_string(), IpAddr::V4(Ipv4Addr::new(172, 16, 0, 2))),
        ("Ethernet".to_string(), IpAddr::V4(Ipv4Addr::new(192, 168, 10, 2))),
        ("rndis0".to_string(), IpAddr::V4(Ipv4Addr::new(192, 168, 42, 129))),
        ("ap0".to_string(), IpAddr::V4(Ipv4Addr::new(192, 168, 43, 1))),
        ("wlan0".to_string(), IpAddr::V4(Ipv4Addr::new(192, 168, 1, 22))),
    ];

    let sorted = filter_and_sort_interfaces(raw, 5331);
    let names: Vec<&str> = sorted.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, vec!["wlan0", "ap0", "rndis0", "Ethernet", "CloudflareWARP"]);
    assert_eq!(sorted[0].kind, "wifi");
    assert_eq!(sorted[1].kind, "wifi");
    assert_eq!(sorted[2].kind, "usb");
    assert_eq!(sorted[3].kind, "ethernet");
    assert_eq!(sorted[4].kind, "tunnel");
}

#[test]
fn device_label_detects_softdrop_native_app() {
    assert_eq!(
        parse_device_label(Some("SoftDropApp/Android Mozilla/5.0 (Linux; Android 13) Chrome/120")),
        "Android (SoftDrop App)"
    );
    assert_eq!(
        parse_device_label(Some("SoftDropApp/Linux")),
        "Linux (SoftDrop App)"
    );
    assert_eq!(
        parse_device_label(Some("Mozilla/5.0 (Linux; Android 13) Chrome/120.0.0.0")),
        "Android (Chrome)"
    );
}

#[tokio::test]
async fn chunked_upload_and_http_range_resume() {
    let (state, dir) = temp_state();
    let creds = state.pair_credentials().await;
    let app = build_router(state);

    let paired = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/pair?t={}", creds.token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let cookie = extract_cookie(&paired);

    // 300 KiB file split into 256 KiB + 44 KiB chunks, uploaded out of order
    let chunk_size: usize = 256 * 1024;
    let total_size: usize = chunk_size + 44 * 1024;
    let mut full = vec![0u8; total_size];
    for (i, b) in full.iter_mut().enumerate() {
        *b = (i % 251) as u8;
    }

    let init_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/uploads/init")
                .header(COOKIE, &cookie)
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(format!(
                    r#"{{"name":"movie.mp4","size":{total_size},"chunk_size":{chunk_size}}}"#
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(init_res.status(), StatusCode::CREATED);
    let init_json: Value = serde_json::from_slice(
        &init_res.into_body().collect().await.unwrap().to_bytes(),
    )
    .unwrap();
    let upload_id = init_json["id"].as_str().unwrap();

    // Send chunk 1 first, simulate refresh, verify GET /api/uploads and resume via /init
    let put1 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri(format!("/api/uploads/{upload_id}/chunk/1"))
                .header(COOKIE, &cookie)
                .header(CONTENT_TYPE, "application/octet-stream")
                .body(Body::from(full[chunk_size..].to_vec()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(put1.status(), StatusCode::NO_CONTENT);

    // Pending upload survives refresh and reports received chunk 1
    let pending_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/uploads")
                .header(COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pending_res.status(), StatusCode::OK);
    let pending_json: Value = serde_json::from_slice(
        &pending_res.into_body().collect().await.unwrap().to_bytes(),
    )
    .unwrap();
    assert_eq!(pending_json.as_array().unwrap().len(), 1);
    assert_eq!(pending_json[0]["received_chunks"], serde_json::json!([1]));

    // Premature complete before chunk 0 arrives must fail with 409 Conflict
    let early_done = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/uploads/{upload_id}/complete"))
                .header(COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(early_done.status(), StatusCode::CONFLICT);

    // Re-init with same name and size returns the existing upload id + received_chunks
    let resume_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/uploads/init")
                .header(COOKIE, &cookie)
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(format!(
                    r#"{{"name":"movie.mp4","size":{total_size},"chunk_size":{chunk_size}}}"#
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resume_res.status(), StatusCode::OK);
    let resume_json: Value = serde_json::from_slice(
        &resume_res.into_body().collect().await.unwrap().to_bytes(),
    )
    .unwrap();
    assert_eq!(resume_json["id"].as_str().unwrap(), upload_id);
    assert_eq!(resume_json["received_chunks"], serde_json::json!([1]));

    // Send remaining chunk 0
    let put0 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri(format!("/api/uploads/{upload_id}/chunk/0"))
                .header(COOKIE, &cookie)
                .header(CONTENT_TYPE, "application/octet-stream")
                .body(Body::from(full[..chunk_size].to_vec()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(put0.status(), StatusCode::NO_CONTENT);

    let done_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/uploads/{upload_id}/complete"))
                .header(COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(done_res.status(), StatusCode::CREATED);
    let done_json: Value = serde_json::from_slice(
        &done_res.into_body().collect().await.unwrap().to_bytes(),
    )
    .unwrap();
    let file_id = done_json[0]["id"].as_str().unwrap();

    // Test HTTP Range 206 Partial Content
    let range_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/files/{file_id}"))
                .header(COOKIE, &cookie)
                .header(RANGE, "bytes=1000-1999")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(range_res.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        range_res.headers().get(ACCEPT_RANGES).unwrap(),
        "bytes"
    );
    assert_eq!(
        range_res.headers().get(CONTENT_RANGE).unwrap(),
        &format!("bytes 1000-1999/{total_size}")
    );
    let slice_bytes = range_res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&slice_bytes[..], &full[1000..=1999]);

    // Invalid range returns 416
    let bad_range = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/files/{file_id}"))
                .header(COOKIE, &cookie)
                .header(RANGE, format!("bytes={total_size}-"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_range.status(), StatusCode::RANGE_NOT_SATISFIABLE);

    // After downloads finish, /api/downloads must return empty list (Drop guard cleaned up)
    tokio::time::sleep(std::time::Duration::from_millis(30)).await;
    let dls_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/downloads")
                .header(COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(dls_res.status(), StatusCode::OK);
    let dls_json: Value = serde_json::from_slice(
        &dls_res.into_body().collect().await.unwrap().to_bytes(),
    )
    .unwrap();
    assert_eq!(dls_json.as_array().unwrap().len(), 0);

    // Downloaded_by should record the downloading peer, and icon endpoint accepts PNG only
    let files_after = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/files")
                .header(COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let files_after_json: Value = serde_json::from_slice(
        &files_after.into_body().collect().await.unwrap().to_bytes(),
    )
    .unwrap();
    let dby = files_after_json[0]["downloaded_by"].as_array().unwrap();
    assert!(!dby.is_empty());

    let bad_icon = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/files/{file_id}/icon"))
                .header(COOKIE, &cookie)
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"icon_data_url":"data:image/svg+xml,<svg/>"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_icon.status(), StatusCode::BAD_REQUEST);

    let ok_icon = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/files/{file_id}/icon"))
                .header(COOKIE, &cookie)
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"icon_data_url":"data:image/png;base64,iVBORw0KGgo="}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ok_icon.status(), StatusCode::OK);

    // Profile avatar update accepts JPEG/PNG and ignores unsafe SVG
    let prof_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/device/profile")
                .header(COOKIE, &cookie)
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"name":"Redmi 10C","avatar":"data:image/jpeg;base64,/9j/4AAQ"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(prof_res.status(), StatusCode::OK);
    let prof_json: Value = serde_json::from_slice(
        &prof_res.into_body().collect().await.unwrap().to_bytes(),
    )
    .unwrap();
    assert_eq!(prof_json["name"], "Redmi 10C");
    assert_eq!(prof_json["avatar"], "data:image/jpeg;base64,/9j/4AAQ");

    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn host_session_reuse_disconnect_and_clear_all_files() {
    let (state, dir) = temp_state();
    let creds = state.pair_credentials().await;

    // Host re-entering multiple times must reuse the single host session (never stack duplicates)
    let h1 = state.get_or_create_host_session("Android (Host)".to_string()).await;
    let _ = state.rename_session(&h1.session_token, "My Phone").await;
    let h2 = state.get_or_create_host_session("Android (Host)".to_string()).await;
    assert_eq!(h1.id, h2.id);
    assert_eq!(h2.name, "My Phone");

    let app = build_router(state.clone());

    // Pair client twice with same name while offline -> must replace stale offline duplicate
    let p1 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/pair/pin")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(format!(r#"{{"pin":"{}","device_name":"Laptop"}}"#, creds.pin)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(p1.status(), StatusCode::OK);

    let p2 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/pair/pin")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(format!(r#"{{"pin":"{}","device_name":"Laptop"}}"#, creds.pin)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(p2.status(), StatusCode::OK);
    let client_cookie = extract_cookie(&p2);
    assert_eq!(state.list_peers().await.len(), 2);

    // Upload a file, then clear all shared files via DELETE /api/files
    let up = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/files/stream?name=sample.txt")
                .header(COOKIE, &client_cookie)
                .body(Body::from("hello"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(up.status(), StatusCode::CREATED);
    assert_eq!(state.list_files().await.len(), 1);

    let clr = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::DELETE)
                .uri("/api/files")
                .header(COOKIE, &client_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(clr.status(), StatusCode::OK);
    assert_eq!(state.list_files().await.len(), 0);

    // Client official disconnect removes it from peers list cleanly
    let disc = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/session/disconnect")
                .header(COOKIE, &client_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(disc.status(), StatusCode::NO_CONTENT);
    assert_eq!(state.list_peers().await.len(), 1);

    let _ = std::fs::remove_dir_all(dir);
}
