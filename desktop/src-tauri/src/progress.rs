use crate::books::Book;
use crate::db;
use rusqlite::OptionalExtension;
use serde::Serialize;

#[derive(Serialize)]
pub struct Progress {
    pub book_id: i64,
    pub locator: String, // EPUB: CFI, PDF: nomor halaman
    pub percent: f64,
    pub updated_at: i64,
}

#[tauri::command]
pub fn get_progress(book_id: i64) -> Result<Option<Progress>, String> {
    let c = db::open().map_err(|e| e.to_string())?;
    c.query_row(
        "SELECT book_id, locator, percent, updated_at FROM progress WHERE book_id = ?1",
        [book_id],
        |r| Ok(Progress { book_id: r.get(0)?, locator: r.get(1)?, percent: r.get(2)?, updated_at: r.get(3)? }),
    )
    .optional()
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_progress(book_id: i64, locator: String, percent: f64) -> Result<(), String> {
    let c = db::open().map_err(|e| e.to_string())?;
    c.execute(
        "INSERT INTO progress (book_id, locator, percent, updated_at)
         VALUES (?1, ?2, ?3, strftime('%s','now'))
         ON CONFLICT(book_id) DO UPDATE SET locator = ?2, percent = ?3, updated_at = excluded.updated_at",
        rusqlite::params![book_id, locator, percent],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn list_recent(limit: u32) -> Result<Vec<Book>, String> {
    Ok(vec![]) // TODO: JOIN progress ORDER BY updated_at DESC
}
