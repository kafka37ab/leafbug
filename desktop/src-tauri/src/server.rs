// Desktop: server lokal untuk iPad. Semua route wajib memakai token sesi.
use crate::{books, db};
use axum::{
    Json, Router,
    extract::{Path, Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Serialize;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Default)]
pub struct AppState {
    session: tokio::sync::Mutex<Option<SessionInfo>>,
    connected: Arc<AtomicBool>,
}

#[derive(Serialize, Clone)]
pub struct SessionInfo {
    pub url: String,    // leafbug://pair?h=<ip>&p=<port>&t=<token>
    pub qr_svg: String, // QR dalam bentuk SVG
}

#[derive(Clone)]
struct Guard {
    bearer: String,
    connected: Arc<AtomicBool>,
}

async fn auth(State(g): State<Guard>, req: Request, next: Next) -> Response {
    let ok = req
        .headers()
        .get(header::AUTHORIZATION)
        .is_some_and(|v| v.as_bytes() == g.bearer.as_bytes());
    if !ok {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    g.connected.store(true, Ordering::Relaxed);
    next.run(req).await
}

async fn list() -> Result<Json<Vec<books::Book>>, StatusCode> {
    books::list_books()
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[derive(Serialize)]
struct Entry {
    hash: String,
    deleted: bool,
}

/// Daftar semua buku di Mac, termasuk yang sudah dihapus, supaya iPad bisa mengikuti.
async fn manifest() -> Result<Json<Vec<Entry>>, StatusCode> {
    let c = db::open().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut q = c
        .prepare("SELECT hash, deleted_at IS NOT NULL FROM books")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let rows = q
        .query_map([], |r| Ok(Entry { hash: r.get(0)?, deleted: r.get(1)? }))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    rows.collect::<Result<Vec<_>, _>>()
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn file(Path(id): Path<i64>) -> Result<Vec<u8>, StatusCode> {
    let c = db::open().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let path: String = c
        .query_row(
            "SELECT path FROM books WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            |r| r.get(0),
        )
        .map_err(|_| StatusCode::NOT_FOUND)?;
    tokio::fs::read(db::resolve(path)).await.map_err(|_| StatusCode::NOT_FOUND)
}

#[tauri::command]
pub async fn start_session(state: tauri::State<'_, AppState>) -> Result<SessionInfo, String> {
    let mut session = state.session.lock().await;
    if let Some(s) = session.as_ref() {
        return Ok(s.clone());
    }

    let ip = local_ip_address::local_ip().map_err(|e| format!("no network: {e}"))?;
    let mut raw = [0u8; 16];
    getrandom::fill(&mut raw).map_err(|e| e.to_string())?;
    let token: String = raw.iter().map(|b| format!("{b:02x}")).collect();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:0")
        .await
        .map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();

    let guard = Guard {
        bearer: format!("Bearer {token}"),
        connected: state.connected.clone(),
    };
    let app = Router::new()
        .route("/api/books", get(list))
        .route("/api/manifest", get(manifest))
        .route("/api/books/{id}/file", get(file))
        .layer(middleware::from_fn_with_state(guard, auth));
    tauri::async_runtime::spawn(async move {
        if let Err(e) = axum::serve(listener, app).await {
            eprintln!("server: {e}");
        }
    });

    let url = format!("leafbug://pair?h={ip}&p={port}&t={token}");
    let qr_svg = qrcode::QrCode::new(&url)
        .map_err(|e| e.to_string())?
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(200, 200)
        .build();
    let info = SessionInfo { url, qr_svg };
    *session = Some(info.clone());
    Ok(info)
}

#[tauri::command]
pub fn session_status(state: tauri::State<'_, AppState>) -> String {
    let connected = state.connected.load(Ordering::Relaxed);
    if connected { "connected" } else { "idle" }.into()
}
