#![allow(dead_code, unused_variables)]

mod annotations;
mod books;
mod collections;
mod db;
mod hashing;
mod library;
mod progress;
mod server;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            db::init().map_err(|e| e.to_string())?;
            use tauri::Manager;
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.set_focus();
            }
            Ok(())
        })
        .manage(server::AppState::default())
        .invoke_handler(tauri::generate_handler![
            server::start_session,
            server::session_status,
            books::list_books,
            books::book_cover,
            books::book_open,
            books::get_favorites,
            books::set_favorite,
            books::delete_book,
            books::get_deleted,
            books::recover_book,
            books::purge_book,
            library::import_books,
            library::scan_folder,
            collections::collections_list,
            collections::collection_create,
            collections::collection_rename,
            collections::collection_delete,
            collections::collection_edit,
            progress::get_progress,
            progress::save_progress,
            progress::list_recent,
            annotations::list_annotations,
            annotations::add_annotation,
            annotations::delete_annotation,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Leafbug");
}
