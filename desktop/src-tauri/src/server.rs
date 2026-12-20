use serde::Serialize;
use std::sync::Mutex;

const TODO: &str = "belum diimplementasi";

#[derive(Default)]
pub struct AppState {
    pub status: Mutex<String>,
}

#[derive(Serialize)]
pub struct SessionInfo {
    pub url: String,    // leafbug://pair?h=<ip>&p=<port>&t=<token>
    pub qr_svg: String, // QR dalam bentuk SVG
}

// TODO (mengikuti server.rs Everlast): axum bind 0.0.0.0, port acak, token sesi.
// Route POST: /api/hello, /api/upload (file buku), /api/progress (sinkron), /api/finish
// Semua route wajib memeriksa token.

#[tauri::command]
pub async fn start_session() -> Result<SessionInfo, String> {
    Err(TODO.into())
}

#[tauri::command]
pub fn session_status() -> Result<String, String> {
    Ok("idle".into())
}
