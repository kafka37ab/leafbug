use crate::{db, hashing};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::path::Path;

const TODO: &str = "belum diimplementasi";

#[derive(Serialize, Default)]
pub struct ImportReport {
    pub added: u32,
    pub skipped_duplicates: u32,
    pub removed: u32,
    pub failed: Vec<String>,
}

/// true = ditambahkan atau dipulihkan, false = sudah ada di library.
pub(crate) fn import_one(c: &Connection, src: &Path) -> Result<bool, String> {
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();
    if ext != "epub" && ext != "pdf" {
        return Err("not an EPUB or PDF file".into());
    }

    let hash = hashing::hash_file(src).map_err(|e| e.to_string())?;
    let found: Option<(i64, bool, String)> = c
        .query_row(
            "SELECT id, deleted_at IS NOT NULL, path FROM books WHERE hash = ?1",
            [&hash],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    if let Some((_, false, path)) = &found {
        if Path::new(&db::resolve(path.clone())).exists() {
            return Ok(false);
        }
    }

    // salin ke file sementara dulu supaya tidak ada salinan setengah jadi
    let rel = format!("books/{hash}/book.{ext}");
    let dest = db::data_dir().join(&rel);
    let part = dest.with_extension("part");
    std::fs::create_dir_all(db::book_dir(&hash)).map_err(|e| e.to_string())?;
    std::fs::copy(src, &part)
        .and_then(|_| std::fs::rename(&part, &dest))
        .map_err(|e| {
            let _ = std::fs::remove_file(&part);
            e.to_string()
        })?;

    // buku yang sudah tercatat (mis. di Recently Deleted) dipulihkan
    if let Some((id, _, _)) = found {
        c.execute(
            "UPDATE books SET deleted_at = NULL, path = ?1 WHERE id = ?2",
            params![rel, id],
        )
        .map_err(|e| e.to_string())?;
        return Ok(true);
    }

    let title = src.file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs() as i64;
    c.execute(
        "INSERT INTO books (hash, title, format, path, added_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![hash, title, ext, rel, now],
    )
    .map_err(|e| {
        let _ = std::fs::remove_dir_all(db::book_dir(&hash));
        e.to_string()
    })?;
    Ok(true)
}

/// Salin buku ke folder data aplikasi lalu catat di database.
#[tauri::command]
pub async fn import_books(paths: Vec<String>) -> Result<ImportReport, String> {
    let c = db::open().map_err(|e| e.to_string())?;

    let mut report = ImportReport::default();
    for p in paths {
        let outcome = import_one(&c, Path::new(&p));
        // added on the iPad: send it to the Mac at the next sync
        if cfg!(target_os = "ios") && outcome.is_ok() {
            let hash = hashing::hash_file(Path::new(&p)).map_err(|e| e.to_string())?;
            c.execute("UPDATE books SET pending = 1 WHERE hash = ?1", [&hash]).map_err(|e| e.to_string())?;
        }
        match outcome {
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
