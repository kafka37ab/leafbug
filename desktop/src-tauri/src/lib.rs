#![allow(dead_code, unused_variables)]

mod annotations;
mod books;
#[cfg(mobile)]
mod client;
mod collections;
mod db;
mod hashing;
mod library;
mod progress;
#[cfg(desktop)]
mod server;

#[tauri::command]
fn is_mobile() -> bool {
    cfg!(mobile)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                use tauri::menu::{Menu, MenuItem, MenuItemKind};
                use tauri::Manager;
                let about = MenuItem::with_id(app, "about", "About Leafbug", true, None::<&str>)?;
                let menu = Menu::default(app.handle())?;
                if let Some(MenuItemKind::Submenu(first)) = menu.items()?.into_iter().next() {
                    first.remove_at(0)?;
                    first.insert(&about, 0)?;
                }
                app.set_menu(menu)?;
                app.on_menu_event(|app, event| {
                    if event.id().as_ref() != "about" {
                        return;
                    }
                    if let Some(w) = app.get_webview_window("about") {
                        let _ = w.set_focus();
                        return;
                    }
                    let url = tauri::WebviewUrl::App("about.html".into());
                    let _ = tauri::WebviewWindowBuilder::new(app, "about", url)
                        .title("")
                        .inner_size(280.0, 230.0)
                        .resizable(false)
                        .minimizable(false)
                        .maximizable(false)
                        .build();
                });
            }
            db::init().map_err(|e| e.to_string())?;
            use tauri::Manager;
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.set_focus();
            }
            #[cfg(mobile)]
            app.handle().plugin(tauri_plugin_barcode_scanner::init())?;
            #[cfg(desktop)]
            app.manage(server::AppState::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            is_mobile,
            #[cfg(desktop)]
            server::start_session,
            #[cfg(desktop)]
            server::session_status,
            #[cfg(mobile)]
            client::sync_from_desktop,
            books::list_books,
            books::book_cover,
            books::save_cover,
            books::book_open,
            books::get_favorites,
            books::set_favorite,
            books::set_want, books::set_meta,
            books::set_finished, books::finished_marks,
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
            progress::record_reading,
            progress::get_stats,
            annotations::list_annotations,
            annotations::add_annotation,
            annotations::delete_annotation,
        ])
        ;
    builder
        .run(tauri::generate_context!())
        .expect("error while running Leafbug");
}
