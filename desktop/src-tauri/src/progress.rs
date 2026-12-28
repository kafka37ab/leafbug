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

#[derive(Serialize)]
pub struct Day {
    pub day: String, // YYYY-MM-DD, local time
    pub seconds: i64,
}

#[derive(Serialize)]
pub struct Stats {
    pub days: Vec<Day>,
    pub pages: i64,
}

#[tauri::command]
pub fn record_reading(book_id: i64, seconds: u32, page: Option<u32>) -> Result<(), String> {
    let c = db::open().map_err(|e| e.to_string())?;
    if seconds > 0 {
        c.execute(
            "INSERT INTO reading_days (day, seconds) VALUES (date('now','localtime'), ?1)
             ON CONFLICT(day) DO UPDATE SET seconds = seconds + ?1",
            [seconds],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(page) = page {
        c.execute(
            "INSERT OR IGNORE INTO pages_read (book_id, page) VALUES (?1, ?2)",
            rusqlite::params![book_id, page],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn get_stats() -> Result<Stats, String> {
    let c = db::open().map_err(|e| e.to_string())?;
    let mut q = c
        .prepare("SELECT day, SUM(seconds) FROM (SELECT day, seconds FROM reading_days UNION ALL SELECT day, seconds FROM peer_days) GROUP BY day ORDER BY day")
        .map_err(|e| e.to_string())?;
    let days = q
        .query_map([], |r| Ok(Day { day: r.get(0)?, seconds: r.get(1)? }))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let pages = c
        .query_row("SELECT COUNT(*) FROM pages_read", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    Ok(Stats { days, pages })
}
