use serde::Serialize;

const TODO: &str = "belum diimplementasi";

#[derive(Serialize, Clone)]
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
    Ok(vec![]) // TODO: SELECT ... WHERE deleted_at IS NULL
}

#[tauri::command]
pub fn book_cover(id: i64) -> Result<Option<String>, String> {
    Ok(None) // TODO: path cover (di dalam library_dir)
}

#[tauri::command]
pub fn book_open(id: i64) -> Result<String, String> {
    Err(TODO.into()) // TODO: kembalikan path file untuk dirender di frontend
}

#[tauri::command]
pub fn get_favorites() -> Result<Vec<i64>, String> {
    Ok(vec![])
}

#[tauri::command]
pub fn set_favorite(id: i64, value: bool) -> Result<(), String> {
    Err(TODO.into())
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
