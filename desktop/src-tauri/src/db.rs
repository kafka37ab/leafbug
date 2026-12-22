use rusqlite::{Connection, Result};
use std::path::PathBuf;

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

/// Folder data aplikasi (database). TODO: pakai API path Tauri agar lintas-OS.
pub fn data_dir() -> PathBuf {
    home().join("Library/Application Support/Leafbug")
}

/// Folder tempat salinan buku disimpan (sama dengan scope assetProtocol).
pub fn library_dir() -> PathBuf {
    home().join("Documents/Leafbug")
}

/// Di iOS folder aplikasi bisa pindah setelah update, jadi path disusun ulang.
pub fn resolve(path: String) -> String {
    if cfg!(target_os = "ios") {
        if let Some(name) = std::path::Path::new(&path).file_name() {
            return library_dir().join("Books").join(name).to_string_lossy().into_owned();
        }
    }
    path
}

pub fn open() -> Result<Connection> {
    let _ = std::fs::create_dir_all(data_dir());
    Connection::open(data_dir().join("leafbug.db"))
}

pub fn init() -> Result<()> {
    let _ = std::fs::create_dir_all(library_dir());
    let c = open()?;
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS books (
             id INTEGER PRIMARY KEY AUTOINCREMENT,
             hash TEXT NOT NULL UNIQUE,
             title TEXT NOT NULL,
             author TEXT,
             format TEXT NOT NULL,
             path TEXT NOT NULL,
             cover TEXT,
             favorite INTEGER NOT NULL DEFAULT 0,
             added_at INTEGER NOT NULL,
             deleted_at INTEGER
         );
         CREATE TABLE IF NOT EXISTS collections (
             id INTEGER PRIMARY KEY AUTOINCREMENT,
             name TEXT NOT NULL UNIQUE,
             created_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS collection_books (
             collection_id INTEGER NOT NULL,
             book_id INTEGER NOT NULL,
             PRIMARY KEY (collection_id, book_id)
         );
         CREATE TABLE IF NOT EXISTS progress (
             book_id INTEGER PRIMARY KEY,
             locator TEXT NOT NULL,
             percent REAL NOT NULL DEFAULT 0,
             updated_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS annotations (
             id INTEGER PRIMARY KEY AUTOINCREMENT,
             book_id INTEGER NOT NULL,
             kind TEXT NOT NULL,
             locator TEXT NOT NULL,
             text TEXT,
             note TEXT,
             color TEXT,
             created_at INTEGER NOT NULL
         );",
    )?;
    Ok(())
}
