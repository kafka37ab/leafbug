// Desktop: server lokal untuk iPad. Semua route wajib memakai token sesi.
use crate::{books, db};
use tauri::Emitter;
use axum::{
    Json, Router,
    extract::{Path, Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Serialize;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Default)]
pub struct AppState {
    session: tokio::sync::Mutex<Option<SessionInfo>>,
    connected: Arc<AtomicBool>,
}

#[derive(Serialize, Clone)]
pub struct SessionInfo {
    pub url: String,    // leafbug://pair?h=<ip>&p=<port>&t=<token>
    pub qr_svg: String, // QR dalam bentuk SVG
}

#[derive(Clone)]
struct Guard {
    bearer: String,
    connected: Arc<AtomicBool>,
}

async fn auth(State(g): State<Guard>, req: Request, next: Next) -> Response {
    let ok = req
        .headers()
        .get(header::AUTHORIZATION)
        .is_some_and(|v| v.as_bytes() == g.bearer.as_bytes());
    if !ok {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    g.connected.store(true, Ordering::Relaxed);
    next.run(req).await
}

async fn list() -> Result<Json<Vec<books::Book>>, StatusCode> {
    books::list_books()
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[derive(Serialize)]
struct Entry {
    hash: String,
    deleted: bool,
}

/// Daftar semua buku di Mac, termasuk yang sudah dihapus, supaya iPad bisa mengikuti.
async fn manifest() -> Result<Json<Vec<Entry>>, StatusCode> {
    let c = db::open().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut q = c
        .prepare("SELECT hash, deleted_at IS NOT NULL FROM books")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let rows = q
        .query_map([], |r| Ok(Entry { hash: r.get(0)?, deleted: r.get(1)? }))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    rows.collect::<Result<Vec<_>, _>>()
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn file(Path(id): Path<i64>) -> Result<Vec<u8>, StatusCode> {
    let c = db::open().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let path: String = c
        .query_row(
            "SELECT path FROM books WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            |r| r.get(0),
        )
        .map_err(|_| StatusCode::NOT_FOUND)?;
    tokio::fs::read(db::resolve(path)).await.map_err(|_| StatusCode::NOT_FOUND)
}

#[tauri::command]
pub async fn start_session(handle: tauri::AppHandle, state: tauri::State<'_, AppState>) -> Result<SessionInfo, String> {
    let mut session = state.session.lock().await;
    let ip = local_ip_address::local_ip().map_err(|e| format!("no network: {e}"))?;
    // A new Wi-Fi address needs a new QR code.
    if let Some(s) = session.as_ref().filter(|s| s.url.contains(&format!("h={ip}&"))) {
        return Ok(s.clone());
    }
    let mut raw = [0u8; 16];
    getrandom::fill(&mut raw).map_err(|e| e.to_string())?;
    let token: String = raw.iter().map(|b| format!("{b:02x}")).collect();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:0")
        .await
        .map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();

    let guard = Guard {
        bearer: format!("Bearer {token}"),
        connected: state.connected.clone(),
    };
    let app = Router::new()
        .route("/api/books", get(list))
        .route("/api/manifest", get(manifest))
        .route("/api/books/{id}/file", get(file))
        .route("/api/ping", {
            let handle = handle.clone();
            post(move || {
                let handle = handle.clone();
                async move {
                    let _ = handle.emit("sync-state", "syncing");
                    StatusCode::NO_CONTENT
                }
            })
        })
        .route("/api/failed", {
            let handle = handle.clone();
            post(move || {
                let handle = handle.clone();
                async move {
                    let _ = handle.emit("sync-state", "failed");
                    StatusCode::NO_CONTENT
                }
            })
        })
        .route("/api/upload", {
            let handle = handle.clone();
            post(move |body: axum::body::Bytes| {
                let handle = handle.clone();
                async move {
                    let receive = || -> Result<(), String> {
                        let split = body.iter().position(|&b| b == b'\n').ok_or("no header")?;
                        let info: books::Upload = serde_json::from_slice(&body[..split]).map_err(|e| e.to_string())?;
                        if !info.hash.bytes().all(|b| b.is_ascii_hexdigit()) || !["epub", "pdf"].contains(&info.ext.as_str()) {
                            return Err("not a book".into());
                        }
                        let dir = db::data_dir().join("upload");
                        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                        let file = dir.join(format!("{}.{}", info.hash, info.ext));
                        let save = || -> Result<(), String> {
                            std::fs::write(&file, &body[split + 1..]).map_err(|e| e.to_string())?;
                            if crate::hashing::hash_file(&file).map_err(|e| e.to_string())? != info.hash {
                                return Err("damaged in transfer".into());
                            }
                            let c = db::open().map_err(|e| e.to_string())?;
                            if crate::library::import_one(&c, &file)? {
                                c.execute(
                                    "UPDATE books SET title = ?1, author = ?2 WHERE hash = ?3",
                                    rusqlite::params![info.title, info.author, info.hash],
                                )
                                .map_err(|e| e.to_string())?;
                            }
                            Ok(())
                        };
                        let saved = save();
                        let _ = std::fs::remove_file(&file);
                        saved
                    };
                    match receive() {
                        Ok(()) => {
                            let _ = handle.emit("want-changed", ());
                            StatusCode::NO_CONTENT
                        }
                        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
                    }
                }
            })
            .layer(axum::extract::DefaultBodyLimit::disable())
        })
        .route("/api/done", {
            let handle = handle.clone();
            post(move || {
                let handle = handle.clone();
                async move {
                    let _ = handle.emit("synced", ());
                    StatusCode::NO_CONTENT
                }
            })
        })
        .route(
            "/api/collections",
            post(|Json(other): Json<books::Shelves>| async move {
                let merge = || -> Result<books::Shelves, String> {
                    let c = db::open().map_err(|e| e.to_string())?;
                    books::merge_shelves(&c, &other)?;
                    books::shelves(&c)
                };
                merge().map(Json).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
            }),
        )
        .route(
            "/api/stats",
            {
                let handle = handle.clone();
                post(move |Json(other): Json<books::Reading>| {
                    let handle = handle.clone();
                    async move {
                        let merge = || -> Result<books::Reading, String> {
                            let c = db::open().map_err(|e| e.to_string())?;
                            books::merge_reading(&c, &other)?;
                            books::reading(&c)
                        };
                        let merged = merge().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                        Ok::<_, StatusCode>(Json(merged))
                    }
                })
            },
        )
        .route("/api/progress", {
            let handle = handle.clone();
            post(move |Json(items): Json<Vec<books::Pos>>| {
                let handle = handle.clone();
                async move {
                    let merge = || -> Result<Vec<books::Pos>, String> {
                        let c = db::open().map_err(|e| e.to_string())?;
                        books::merge_pos(&c, &items)?;
                        books::pos_list(&c)
                    };
                    let merged = merge().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                    let _ = handle.emit("want-changed", ());
                    Ok::<_, StatusCode>(Json(merged))
                }
            })
        })
        .route("/api/finished", {
            let handle = handle.clone();
            post(move |Json(items): Json<Vec<books::Done>>| {
                let handle = handle.clone();
                async move {
                    let merge = || -> Result<Vec<books::Done>, String> {
                        let c = db::open().map_err(|e| e.to_string())?;
                        books::merge_done(&c, &items)?;
                        books::done_list(&c)
                    };
                    let merged = merge().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                    let _ = handle.emit("want-changed", ());
                    Ok::<_, StatusCode>(Json(merged))
                }
            })
        })
        .route("/api/favorites", {
            let handle = handle.clone();
            post(move |Json(items): Json<Vec<books::Fav>>| {
                let handle = handle.clone();
                async move {
                    let merge = || -> Result<Vec<books::Fav>, String> {
                        let c = db::open().map_err(|e| e.to_string())?;
                        books::merge_fav(&c, &items)?;
                        books::fav_list(&c)
                    };
                    let merged = merge().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                    let _ = handle.emit("want-changed", ());
                    Ok::<_, StatusCode>(Json(merged))
                }
            })
        })
        .route(
            "/api/want",
            post(move |Json(items): Json<Vec<books::Want>>| {
                let handle = handle.clone();
                async move {
                    let merge = || -> Result<Vec<books::Want>, String> {
                        let c = db::open().map_err(|e| e.to_string())?;
                        books::merge_want(&c, &items)?;
                        books::want_list(&c)
                    };
                    let merged = merge().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                    let _ = handle.emit("want-changed", ());
                    Ok::<_, StatusCode>(Json(merged))
                }
            }),
        )
        .layer(middleware::from_fn_with_state(guard, auth));
    tauri::async_runtime::spawn(async move {
        if let Err(e) = axum::serve(listener, app).await {
            eprintln!("server: {e}");
        }
    });

    let url = format!("leafbug://pair?h={ip}&p={port}&t={token}");
    let qr_svg = qrcode::QrCode::new(&url)
        .map_err(|e| e.to_string())?
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(200, 200)
        .build();
    let info = SessionInfo { url, qr_svg };
    *session = Some(info.clone());
    Ok(info)
}

#[tauri::command]
pub fn session_status(state: tauri::State<'_, AppState>) -> String {
    let connected = state.connected.load(Ordering::Relaxed);
    if connected { "connected" } else { "idle" }.into()
}
