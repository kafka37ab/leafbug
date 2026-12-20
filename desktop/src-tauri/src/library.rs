use serde::Serialize;

const TODO: &str = "belum diimplementasi";

#[derive(Serialize, Default)]
pub struct ImportReport {
    pub added: u32,
    pub skipped_duplicates: u32,
    pub failed: Vec<String>,
}

/// Impor file buku: hash -> cek duplikat -> salin ke library_dir -> baca metadata -> INSERT.
#[tauri::command]
pub fn import_books(paths: Vec<String>) -> Result<ImportReport, String> {
    Err(TODO.into())
}

/// Pindai folder (walkdir) untuk *.epub / *.pdf, lalu impor.
#[tauri::command]
pub fn scan_folder(path: String) -> Result<ImportReport, String> {
    Err(TODO.into())
}
