use crate::db;
use serde::Serialize;

const TODO: &str = "belum diimplementasi";

#[derive(Serialize, serde::Deserialize, Clone)]
pub struct Book {
    pub id: i64,
    pub hash: String,
    pub title: String,
    pub author: Option<String>,
    pub format: String, // "epub" | "pdf"
    pub path: String,
    pub favorite: bool,
    pub added_at: i64,
}

#[tauri::command]
pub fn list_books() -> Result<Vec<Book>, String> {
    let c = db::open().map_err(|e| e.to_string())?;
    let mut q = c
        .prepare(
            "SELECT id, hash, title, author, format, path, favorite, added_at
             FROM books WHERE deleted_at IS NULL ORDER BY id",
        )
        .map_err(|e| e.to_string())?;
    let rows = q
        .query_map([], |r| {
            Ok(Book {
                id: r.get(0)?,
                hash: r.get(1)?,
                title: r.get(2)?,
                author: r.get(3)?,
                format: r.get(4)?,
                path: db::resolve(r.get(5)?),
                favorite: r.get(6)?,
                added_at: r.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let books: Result<Vec<Book>, _> = rows.collect();
    books.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn book_cover(id: i64) -> Result<Option<String>, String> {
    Ok(None) // TODO: path cover (di dalam library_dir)
}

#[tauri::command]
pub fn book_open(id: i64) -> Result<String, String> {
    let c = db::open().map_err(|e| e.to_string())?;
    c.query_row("SELECT path FROM books WHERE id = ?1", [id], |r| r.get(0))
        .map(db::resolve)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_favorites() -> Result<Vec<i64>, String> {
    Ok(vec![])
}

#[tauri::command]
pub fn set_favorite(id: i64, value: bool) -> Result<(), String> {
    let c = db::open().map_err(|e| e.to_string())?;
    c.execute("UPDATE books SET favorite = ?1 WHERE id = ?2", rusqlite::params![value, id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_book(id: i64) -> Result<(), String> {
    Err(TODO.into()) // TODO: set deleted_at (soft delete)
}

#[tauri::command]
pub fn get_deleted() -> Result<Vec<Book>, String> {
    Ok(vec![])
}

#[tauri::command]
pub fn recover_book(id: i64) -> Result<(), String> {
    Err(TODO.into())
}

#[tauri::command]
pub fn purge_book(id: i64) -> Result<(), String> {
    Err(TODO.into()) // TODO: hapus baris + file (crate `trash`)
}
