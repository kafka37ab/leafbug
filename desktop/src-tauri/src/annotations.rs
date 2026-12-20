use serde::{Deserialize, Serialize};

const TODO: &str = "belum diimplementasi";

#[derive(Serialize, Deserialize, Clone)]
pub struct Annotation {
    #[serde(default)]
    pub id: i64,
    pub book_id: i64,
    pub kind: String, // "highlight" | "note" | "bookmark"
    pub locator: String,
    pub text: Option<String>,
    pub note: Option<String>,
    pub color: Option<String>,
    #[serde(default)]
    pub created_at: i64,
}

#[tauri::command]
pub fn list_annotations(book_id: Option<i64>) -> Result<Vec<Annotation>, String> {
    Ok(vec![])
}

#[tauri::command]
pub fn add_annotation(a: Annotation) -> Result<Annotation, String> {
    Err(TODO.into())
}

#[tauri::command]
pub fn delete_annotation(id: i64) -> Result<(), String> {
    Err(TODO.into())
}
