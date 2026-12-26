use crate::db;
use serde::Serialize;

const TODO: &str = "belum diimplementasi";

#[derive(Serialize)]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub book_ids: Vec<i64>,
}

#[tauri::command]
pub fn collections_list() -> Result<Vec<Collection>, String> {
    let c = db::open().map_err(|e| e.to_string())?;
    let books = |id: i64| -> rusqlite::Result<Vec<i64>> {
        let mut q = c.prepare("SELECT book_id FROM collection_books WHERE collection_id = ?1")?;
        let ids = q.query_map([id], |r| r.get(0))?;
        ids.collect()
    };
    let list = || -> rusqlite::Result<Vec<Collection>> {
        let mut q = c.prepare("SELECT id, name FROM collections ORDER BY id")?;
        let rows = q.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        rows.map(|row| {
            let (id, name) = row?;
            Ok(Collection { id, name, book_ids: books(id)? })
        })
        .collect()
    };
    list().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn collection_create(name: String, book_ids: Vec<i64>) -> Result<Collection, String> {
    let c = db::open().map_err(|e| e.to_string())?;
    // nama duplikat ditolak oleh UNIQUE
    c.execute(
        "INSERT INTO collections (name, created_at) VALUES (?1, strftime('%s','now'))",
        [&name],
    )
    .map_err(|e| e.to_string())?;
    let id = c.last_insert_rowid();
    for book in &book_ids {
        c.execute("INSERT OR IGNORE INTO collection_books VALUES (?1, ?2)", [id, *book])
            .map_err(|e| e.to_string())?;
    }
    Ok(Collection { id, name, book_ids })
}

#[tauri::command]
pub fn collection_rename(id: i64, name: String) -> Result<(), String> {
    let c = db::open().map_err(|e| e.to_string())?;
    c.execute("UPDATE collections SET name = ?1 WHERE id = ?2", rusqlite::params![name, id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn collection_delete(id: i64) -> Result<(), String> {
    let c = db::open().map_err(|e| e.to_string())?;
    // hanya koleksinya yang dihapus, bukunya tetap ada
    for sql in ["DELETE FROM collection_books WHERE collection_id = ?1", "DELETE FROM collections WHERE id = ?1"] {
        c.execute(sql, [id]).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn collection_edit(id: i64, book_ids: Vec<i64>) -> Result<(), String> {
    let mut c = db::open().map_err(|e| e.to_string())?;
    // ganti seluruh isi koleksi dalam satu transaksi
    let tx = c.transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM collection_books WHERE collection_id = ?1", [id])
        .map_err(|e| e.to_string())?;
    for book in book_ids {
        tx.execute("INSERT OR IGNORE INTO collection_books VALUES (?1, ?2)", [id, book])
            .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())
}
