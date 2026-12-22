use crate::{db, hashing};
use rusqlite::{Connection, params};
use serde::Serialize;
use std::path::Path;

const TODO: &str = "belum diimplementasi";

#[derive(Serialize, Default)]
pub struct ImportReport {
    pub added: u32,
    pub skipped_duplicates: u32,
    pub failed: Vec<String>,
}

/// true = ditambahkan, false = sudah ada di library.
pub(crate) fn import_one(c: &Connection, src: &Path, dir: &Path) -> Result<bool, String> {
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();
    if ext != "epub" && ext != "pdf" {
        return Err("not an EPUB or PDF file".into());
    }

    let hash = hashing::hash_file(src).map_err(|e| e.to_string())?;
    let found: i64 = c
        .query_row("SELECT COUNT(*) FROM books WHERE hash = ?1", [&hash], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if found > 0 {
        return Ok(false);
    }

    let title = src.file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled");
    let mut dest = dir.join(format!("{title}.{ext}"));
    if dest.exists() {
        dest = dir.join(format!("{title}-{}.{ext}", &hash[..8]));
    }
    if !dest.exists() {
        std::fs::copy(src, &dest).map_err(|e| e.to_string())?;
    }

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs() as i64;
    c.execute(
        "INSERT INTO books (hash, title, format, path, added_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![hash, title, ext, dest.to_string_lossy().into_owned(), now],
    )
    .map_err(|e| e.to_string())?;
    Ok(true)
}

/// Salin buku ke ~/Documents/Leafbug/Books lalu catat di database.
#[tauri::command]
pub async fn import_books(paths: Vec<String>) -> Result<ImportReport, String> {
    let dir = db::library_dir().join("Books");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let c = db::open().map_err(|e| e.to_string())?;

    let mut report = ImportReport::default();
    for p in paths {
        match import_one(&c, Path::new(&p), &dir) {
            Ok(true) => report.added += 1,
            Ok(false) => report.skipped_duplicates += 1,
            Err(e) => report.failed.push(format!("{p}: {e}")),
        }
    }
    Ok(report)
}

/// Pindai folder (walkdir) untuk *.epub / *.pdf, lalu impor.
#[tauri::command]
pub fn scan_folder(path: String) -> Result<ImportReport, String> {
    Err(TODO.into())
}
