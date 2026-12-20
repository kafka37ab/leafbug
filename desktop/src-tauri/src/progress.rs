use crate::books::Book;
use serde::Serialize;

const TODO: &str = "belum diimplementasi";

#[derive(Serialize)]
pub struct Progress {
    pub book_id: i64,
    pub locator: String, // EPUB: CFI, PDF: nomor halaman
    pub percent: f64,
    pub updated_at: i64,
}

#[tauri::command]
pub fn get_progress(book_id: i64) -> Result<Option<Progress>, String> {
    Ok(None)
}

#[tauri::command]
pub fn save_progress(book_id: i64, locator: String, percent: f64) -> Result<(), String> {
    Err(TODO.into()) // TODO: UPSERT
}

#[tauri::command]
pub fn list_recent(limit: u32) -> Result<Vec<Book>, String> {
    Ok(vec![]) // TODO: JOIN progress ORDER BY updated_at DESC
}
