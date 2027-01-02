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
    c.execute("UPDATE books SET want = ?1, want_at = CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER) WHERE id = ?2", rusqlite::params![value, id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn set_favorite(id: i64, value: bool) -> Result<(), String> {
    let c = db::open().map_err(|e| e.to_string())?;
    c.execute("UPDATE books SET favorite = ?1, fav_at = CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER) WHERE id = ?2", rusqlite::params![value, id])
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

#[derive(Serialize, serde::Deserialize)]
pub struct Want {
    pub hash: String,
    pub want: bool,
    pub want_at: i64,
}

pub(crate) fn want_list(c: &Connection) -> Result<Vec<Want>, String> {
    let mut q = c.prepare("SELECT hash, want, want_at FROM books").map_err(|e| e.to_string())?;
    let rows = q
        .query_map([], |r| Ok(Want { hash: r.get(0)?, want: r.get(1)?, want_at: r.get(2)? }))
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

/// The later change wins. On a tie (marks made before syncing existed), a mark is kept.
pub(crate) fn merge_want(c: &Connection, list: &[Want]) -> Result<(), String> {
    for w in list {
        c.execute(
            "UPDATE books SET want = CASE WHEN ?2 > want_at THEN ?1 WHEN ?2 = want_at THEN (want OR ?1) ELSE want END, want_at = MAX(want_at, ?2) WHERE hash = ?3",
            rusqlite::params![w.want, w.want_at, w.hash],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[derive(Serialize, serde::Deserialize)]
pub struct Fav {
    pub hash: String,
    pub favorite: bool,
    pub fav_at: i64,
}

pub(crate) fn fav_list(c: &Connection) -> Result<Vec<Fav>, String> {
    let mut q = c.prepare("SELECT hash, favorite, fav_at FROM books").map_err(|e| e.to_string())?;
    let rows = q
        .query_map([], |r| Ok(Fav { hash: r.get(0)?, favorite: r.get(1)?, fav_at: r.get(2)? }))
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

/// The later change wins. On a tie (marks made before syncing existed), a mark is kept.
pub(crate) fn merge_fav(c: &Connection, list: &[Fav]) -> Result<(), String> {
    for f in list {
        c.execute(
            "UPDATE books SET favorite = CASE WHEN ?2 > fav_at THEN ?1 WHEN ?2 = fav_at THEN (favorite OR ?1) ELSE favorite END, fav_at = MAX(fav_at, ?2) WHERE hash = ?3",
            rusqlite::params![f.favorite, f.fav_at, f.hash],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn set_finished(id: i64, value: bool) -> Result<(), String> {
    let c = db::open().map_err(|e| e.to_string())?;
    c.execute("UPDATE books SET finished = ?1, finished_at = CAST((julianday('now') - 2440587.5) * 86400000 AS INTEGER) WHERE id = ?2", rusqlite::params![value, id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn finished_marks() -> Result<Vec<(i64, bool, i64)>, String> {
    let c = db::open().map_err(|e| e.to_string())?;
    let mut q = c.prepare("SELECT id, finished, finished_at FROM books").map_err(|e| e.to_string())?;
    let rows = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[derive(Serialize, serde::Deserialize)]
pub struct Done {
    pub hash: String,
    pub finished: bool,
    pub finished_at: i64,
}

pub(crate) fn done_list(c: &Connection) -> Result<Vec<Done>, String> {
    let mut q = c.prepare("SELECT hash, finished, finished_at FROM books").map_err(|e| e.to_string())?;
    let rows = q
        .query_map([], |r| Ok(Done { hash: r.get(0)?, finished: r.get(1)?, finished_at: r.get(2)? }))
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub(crate) fn merge_done(c: &Connection, list: &[Done]) -> Result<(), String> {
    for d in list {
        c.execute(
            "UPDATE books SET finished = CASE WHEN ?2 > finished_at THEN ?1 WHEN ?2 = finished_at THEN (finished OR ?1) ELSE finished END, finished_at = MAX(finished_at, ?2) WHERE hash = ?3",
            rusqlite::params![d.finished, d.finished_at, d.hash],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[derive(Serialize, serde::Deserialize)]
pub struct Pos {
    pub hash: String,
    pub locator: String,
    pub percent: f64,
    pub updated_at: i64,
}

pub(crate) fn pos_list(c: &Connection) -> Result<Vec<Pos>, String> {
    let mut q = c
        .prepare("SELECT b.hash, p.locator, p.percent, p.updated_at FROM progress p JOIN books b ON b.id = p.book_id")
        .map_err(|e| e.to_string())?;
    let rows = q
        .query_map([], |r| Ok(Pos { hash: r.get(0)?, locator: r.get(1)?, percent: r.get(2)?, updated_at: r.get(3)? }))
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

/// The latest reading wins.
pub(crate) fn merge_pos(c: &Connection, list: &[Pos]) -> Result<(), String> {
    for p in list {
        c.execute(
            "INSERT INTO progress (book_id, locator, percent, updated_at) SELECT id, ?2, ?3, ?4 FROM books WHERE hash = ?1 ON CONFLICT(book_id) DO UPDATE SET locator = excluded.locator, percent = excluded.percent, updated_at = excluded.updated_at WHERE excluded.updated_at > progress.updated_at",
            rusqlite::params![p.hash, p.locator, p.percent, p.updated_at],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[derive(Serialize, serde::Deserialize)]
pub struct Reading {
    /// time recorded on the sending device only: (day, seconds)
    pub days: Vec<(String, i64)>,
    /// pages read: (book hash, page)
    pub pages: Vec<(String, i64)>,
}

fn pairs(c: &Connection, sql: &str) -> Result<Vec<(String, i64)>, String> {
    let mut q = c.prepare(sql).map_err(|e| e.to_string())?;
    let rows = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub(crate) fn reading(c: &Connection) -> Result<Reading, String> {
    Ok(Reading {
        days: pairs(c, "SELECT day, seconds FROM reading_days")?,
        pages: pairs(c, "SELECT b.hash, p.page FROM pages_read p JOIN books b ON b.id = p.book_id")?,
    })
}

/// Time from both devices adds up; a page read on both counts once.
pub(crate) fn merge_reading(c: &Connection, other: &Reading) -> Result<(), String> {
    let tx = c.unchecked_transaction().map_err(|e| e.to_string())?;
    for (day, seconds) in &other.days {
        tx.execute(
            "INSERT INTO peer_days (day, seconds) VALUES (?1, ?2) ON CONFLICT(day) DO UPDATE SET seconds = MAX(seconds, excluded.seconds)",
            rusqlite::params![day, seconds],
        )
        .map_err(|e| e.to_string())?;
    }
    for (hash, page) in &other.pages {
        tx.execute(
            "INSERT OR IGNORE INTO pages_read (book_id, page) SELECT id, ?2 FROM books WHERE hash = ?1",
            rusqlite::params![hash, page],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())
}

#[derive(Serialize, serde::Deserialize)]
pub struct Shelf {
    pub uid: String,
    pub name: String,
    pub renamed_at: i64,
    pub books: Vec<String>,
}

#[derive(Serialize, serde::Deserialize)]
pub struct Shelves {
    pub list: Vec<Shelf>,
    pub gone: Vec<String>,
}

/// Collections with books in them (empty ones are hidden in the app), plus deletions.
pub(crate) fn shelves(c: &Connection) -> Result<Shelves, String> {
    let run = || -> rusqlite::Result<Shelves> {
        let mut q = c.prepare("SELECT id, uid, name, renamed_at FROM collections WHERE id IN (SELECT collection_id FROM collection_books)")?;
        let rows = q
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut inside = c.prepare("SELECT b.hash FROM collection_books x JOIN books b ON b.id = x.book_id WHERE x.collection_id = ?1")?;
        let mut list = Vec::new();
        for (id, uid, name, renamed_at) in rows {
            let books = inside.query_map([id], |r| r.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
            list.push(Shelf { uid, name, renamed_at, books });
        }
        let mut g = c.prepare("SELECT uid FROM collection_gone")?;
        let gone = g.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
        Ok(Shelves { list, gone })
    };
    run().map_err(|e| e.to_string())
}

pub(crate) fn merge_shelves(c: &Connection, other: &Shelves) -> Result<(), String> {
    use rusqlite::OptionalExtension;
    let run = || -> rusqlite::Result<()> {
        let tx = c.unchecked_transaction()?;
        for uid in &other.gone {
            tx.execute("INSERT OR IGNORE INTO collection_gone VALUES (?1)", [uid])?;
            tx.execute("DELETE FROM collection_books WHERE collection_id IN (SELECT id FROM collections WHERE uid = ?1)", [uid])?;
            tx.execute("DELETE FROM collections WHERE uid = ?1", [uid])?;
        }
        for s in &other.list {
            let dead: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM collection_gone WHERE uid = ?1)", [&s.uid], |r| r.get(0))?;
            if dead {
                continue;
            }
            // same identity first, otherwise the same name made separately on each device
            let found: Option<i64> = tx
                .query_row("SELECT id FROM collections WHERE uid = ?1 OR name = ?2 ORDER BY uid = ?1 DESC LIMIT 1", rusqlite::params![s.uid, s.name], |r| r.get(0))
                .optional()?;
            let id = match found {
                Some(id) => id,
                None => {
                    tx.execute("INSERT INTO collections (name, created_at, uid, renamed_at) VALUES (?1, strftime('%s','now'), ?2, ?3)", rusqlite::params![s.name, s.uid, s.renamed_at])?;
                    tx.last_insert_rowid()
                }
            };
            tx.execute("UPDATE collections SET uid = ?1 WHERE id = ?2 AND name = ?3 AND uid > ?1", rusqlite::params![s.uid, id, s.name])?;
            let renamed: i64 = tx.query_row("SELECT renamed_at FROM collections WHERE id = ?1", [id], |r| r.get(0))?;
            if s.renamed_at > renamed {
                tx.execute("UPDATE OR IGNORE collections SET name = ?1 WHERE id = ?2", rusqlite::params![s.name, id])?;
                tx.execute("UPDATE collections SET renamed_at = ?1 WHERE id = ?2", rusqlite::params![s.renamed_at, id])?;
            }
            for hash in &s.books {
                tx.execute("INSERT OR IGNORE INTO collection_books SELECT ?1, id FROM books WHERE hash = ?2", rusqlite::params![id, hash])?;
            }
        }
        tx.commit()
    };
    run().map_err(|e| e.to_string())
}

/// Sent ahead of the file when the iPad uploads a book.
#[derive(Serialize, serde::Deserialize)]
pub struct Upload {
    pub hash: String,
    pub ext: String,
    pub title: String,
    pub author: Option<String>,
}

/// Books the Mac has not received yet, with their file paths.
pub(crate) fn pending(c: &Connection) -> Result<Vec<(Upload, String)>, String> {
    let mut q = c
        .prepare("SELECT hash, format, title, author, path FROM books WHERE pending = 1 AND deleted_at IS NULL")
        .map_err(|e| e.to_string())?;
    let rows = q
        .query_map([], |r| Ok((Upload { hash: r.get(0)?, ext: r.get(1)?, title: r.get(2)?, author: r.get(3)? }, r.get(4)?)))
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}
