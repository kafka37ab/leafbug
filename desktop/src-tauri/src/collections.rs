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
    Ok(vec![])
}

#[tauri::command]
pub fn collection_create(name: String, book_ids: Vec<i64>) -> Result<Collection, String> {
    Err(TODO.into()) // TODO: tolak nama duplikat
}

#[tauri::command]
pub fn collection_rename(id: i64, name: String) -> Result<(), String> {
    Err(TODO.into())
}

#[tauri::command]
pub fn collection_delete(id: i64) -> Result<(), String> {
    Err(TODO.into())
}

#[tauri::command]
pub fn collection_edit(id: i64, book_ids: Vec<i64>) -> Result<(), String> {
    Err(TODO.into())
}
