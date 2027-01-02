use rusqlite::{Connection, Result};
use std::path::PathBuf;

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

/// Folder data aplikasi (database). TODO: pakai API path Tauri agar lintas-OS.
pub fn data_dir() -> PathBuf {
    home().join("Library/Application Support/Leafbug")
}

/// Lokasi lama salinan buku. Hanya dipakai untuk migrasi.
pub fn old_library_dir() -> PathBuf {
    home().join("Documents/Leafbug")
}

/// Folder satu buku: berisi book.<ext> dan cover.jpg.
pub fn book_dir(hash: &str) -> PathBuf {
    data_dir().join("books").join(hash)
}

/// Path di database relatif terhadap data_dir(). Path absolut = data lama.
pub fn resolve(path: String) -> String {
    let p = std::path::Path::new(&path);
    if p.is_relative() {
        return data_dir().join(p).to_string_lossy().into_owned();
    }
    // Di iOS folder aplikasi bisa pindah setelah update
    if cfg!(target_os = "ios") {
        if let Some(name) = p.file_name() {
            return old_library_dir().join("Books").join(name).to_string_lossy().into_owned();
        }
    }
    path
}

/// Pindahkan buku lama ke books/<hash>/. Aman dijalankan berulang;
/// buku yang gagal dibiarkan di tempat lama dan dicoba lagi saat start berikutnya.
fn migrate(c: &Connection) -> Result<()> {
    let rows: Vec<(i64, String, String, String)> = {
        let mut q = c.prepare("SELECT id, hash, format, path FROM books")?;
        let rows = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        rows.collect::<Result<_>>()?
    };
    for (id, hash, format, path) in rows {
        if std::path::Path::new(&path).is_relative() {
            continue;
        }
        let old = PathBuf::from(resolve(path));
        let rel = format!("books/{hash}/book.{format}");
        let new = data_dir().join(&rel);
        let part = new.with_extension("part");
        let copied = std::fs::create_dir_all(book_dir(&hash))
            .and_then(|_| std::fs::copy(&old, &part))
            .and_then(|_| std::fs::rename(&part, &new));
        if let Err(e) = copied {
            eprintln!("migrate {}: {e}", old.display());
            let _ = std::fs::remove_file(&part);
            continue;
        }
        c.execute("UPDATE books SET path = ?1 WHERE id = ?2", rusqlite::params![rel, id])?;
        if old.starts_with(old_library_dir()) {
            let _ = std::fs::remove_file(old);
        }
    }
    Ok(())
}

pub fn open() -> Result<Connection> {
    let _ = std::fs::create_dir_all(data_dir());
    Connection::open(data_dir().join("leafbug.db"))
}

pub fn init() -> Result<()> {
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
         );
         CREATE TABLE IF NOT EXISTS reading_days (
             day TEXT PRIMARY KEY,
             seconds INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS pages_read (
             book_id INTEGER NOT NULL,
             page INTEGER NOT NULL,
             PRIMARY KEY (book_id, page)
         );",
    )?;
    // kolom baru untuk database lama; error "duplicate column" berarti sudah ada
    if let Err(e) = c.execute("ALTER TABLE books ADD COLUMN want INTEGER NOT NULL DEFAULT 0", []) {
        if !e.to_string().contains("duplicate column") {
            return Err(e);
        }
    }
    if let Err(e) = c.execute("ALTER TABLE books ADD COLUMN want_at INTEGER NOT NULL DEFAULT 0", []) {
        if !e.to_string().contains("duplicate column") {
            return Err(e);
        }
    }
    if let Err(e) = c.execute("ALTER TABLE books ADD COLUMN fav_at INTEGER NOT NULL DEFAULT 0", []) {
        if !e.to_string().contains("duplicate column") {
            return Err(e);
        }
    }
    for column in ["finished", "finished_at"] {
        if let Err(e) = c.execute(&format!("ALTER TABLE books ADD COLUMN {column} INTEGER NOT NULL DEFAULT 0"), []) {
            if !e.to_string().contains("duplicate column") {
                return Err(e);
            }
        }
    }
    // reading time recorded on the other device, kept apart so it is never counted twice
    c.execute("CREATE TABLE IF NOT EXISTS peer_days (day TEXT PRIMARY KEY, seconds INTEGER NOT NULL)", [])?;
    // collections get an identity shared between devices, and remember deletions
    for column in ["uid TEXT", "renamed_at INTEGER NOT NULL DEFAULT 0"] {
        if let Err(e) = c.execute(&format!("ALTER TABLE collections ADD COLUMN {column}"), []) {
            if !e.to_string().contains("duplicate column") {
                return Err(e);
            }
        }
    }
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS collection_gone (uid TEXT PRIMARY KEY);
         UPDATE collections SET uid = lower(hex(randomblob(16))) WHERE uid IS NULL;
         CREATE TRIGGER IF NOT EXISTS collection_new AFTER INSERT ON collections WHEN NEW.uid IS NULL
         BEGIN UPDATE collections SET uid = lower(hex(randomblob(16))) WHERE id = NEW.id; END;
         CREATE TRIGGER IF NOT EXISTS collection_renamed AFTER UPDATE OF name ON collections
         BEGIN UPDATE collections SET renamed_at = CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER) WHERE id = NEW.id; END;
         CREATE TRIGGER IF NOT EXISTS collection_deleted AFTER DELETE ON collections WHEN OLD.uid IS NOT NULL
         BEGIN INSERT OR IGNORE INTO collection_gone VALUES (OLD.uid); END;",
    )?;
    // pending = added on the iPad and not yet on the Mac
    if let Err(e) = c.execute("ALTER TABLE books ADD COLUMN pending INTEGER NOT NULL DEFAULT 0", []) {
        if !e.to_string().contains("duplicate column") {
            return Err(e);
        }
    }
    migrate(&c)?;
    Ok(())
}
