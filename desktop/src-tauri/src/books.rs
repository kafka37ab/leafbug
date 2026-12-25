use crate::db;
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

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
    #[serde(default)]
    pub want: bool,
}

fn query_books(c: &Connection, filter: &str) -> Result<Vec<Book>, String> {
    let sql = format!(
        "SELECT id, hash, title, author, format, path, favorite, added_at, want FROM books WHERE {filter}"
    );
    let mut q = c.prepare(&sql).map_err(|e| e.to_string())?;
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
                want: r.get(8)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let books: Result<Vec<Book>, _> = rows.collect();
    books.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_books() -> Result<Vec<Book>, String> {
    let c = db::open().map_err(|e| e.to_string())?;
    query_books(&c, "deleted_at IS NULL ORDER BY id")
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
pub fn set_want(id: i64, value: bool) -> Result<(), String> {
    let c = db::open().map_err(|e| e.to_string())?;
    c.execute("UPDATE books SET want = ?1 WHERE id = ?2", rusqlite::params![value, id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn set_favorite(id: i64, value: bool) -> Result<(), String> {
    let c = db::open().map_err(|e| e.to_string())?;
    c.execute("UPDATE books SET favorite = ?1 WHERE id = ?2", rusqlite::params![value, id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Hapus lunak: buku pindah ke Recently Deleted dan masih bisa dikembalikan.
#[tauri::command]
pub fn delete_book(id: i64) -> Result<(), String> {
    if cfg!(target_os = "ios") {
        return Err("Manage books on your Mac".into());
    }
    let c = db::open().map_err(|e| e.to_string())?;
    c.execute(
        "UPDATE books SET deleted_at = strftime('%s','now') WHERE id = ?1 AND deleted_at IS NULL",
        [id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_deleted() -> Result<Vec<Book>, String> {
    let c = db::open().map_err(|e| e.to_string())?;
    query_books(&c, "deleted_at IS NOT NULL ORDER BY deleted_at DESC")
}

#[tauri::command]
pub fn recover_book(id: i64) -> Result<(), String> {
    if cfg!(target_os = "ios") {
        return Err("Manage books on your Mac".into());
    }
    let c = db::open().map_err(|e| e.to_string())?;
    c.execute("UPDATE books SET deleted_at = NULL WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Hapus permanen: baris database, data terkait, dan salinan file di folder library.
pub(crate) fn purge_row(c: &Connection, id: i64) -> Result<(), String> {
    let found: Option<(String, String)> = c
        .query_row("SELECT hash, path FROM books WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(|e| e.to_string())?;
    for sql in [
        "DELETE FROM collection_books WHERE book_id = ?1",
        "DELETE FROM progress WHERE book_id = ?1",
        "DELETE FROM annotations WHERE book_id = ?1",
        "DELETE FROM books WHERE id = ?1",
    ] {
        c.execute(sql, [id]).map_err(|e| e.to_string())?;
    }
    if let Some((hash, path)) = found {
        // hanya salinan milik aplikasi yang boleh dihapus, bukan file asli pengguna
        let old = std::path::PathBuf::from(db::resolve(path));
        if old.starts_with(db::old_library_dir()) {
            let _ = std::fs::remove_file(old);
        }
        if !hash.is_empty() {
            let _ = std::fs::remove_dir_all(db::book_dir(&hash));
        }
    }
    Ok(())
}

/// Simpan sampul di samping file bukunya.
#[tauri::command]
pub fn save_cover(hash: String, bytes: Vec<u8>) -> Result<(), String> {
    if hash.len() != 64 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("invalid hash".into());
    }
    std::fs::write(db::book_dir(&hash).join("cover.jpg"), bytes).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn purge_book(id: i64) -> Result<(), String> {
    if cfg!(target_os = "ios") {
        return Err("Manage books on your Mac".into());
    }
    let c = db::open().map_err(|e| e.to_string())?;
    purge_row(&c, id)
}

#[tauri::command]
pub fn set_meta(id: i64, title: String, author: String) -> Result<(), String> {
    let c = db::open().map_err(|e| e.to_string())?;
    c.execute("UPDATE books SET title = ?1, author = NULLIF(?2, '') WHERE id = ?3", rusqlite::params![title, author, id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
