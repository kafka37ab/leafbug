// iPad: ambil buku dari desktop memakai alamat di dalam QR.
use crate::{books, books::Book, db, library};
use serde::Serialize;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Runtime};

/// Dikirim ke tampilan lewat event "sync-progress".
#[derive(Serialize, Clone, Default)]
struct SyncProgress {
    stage: &'static str, // connecting | downloading | done
    done: usize,
    total: usize,
    added: usize,
    skipped: usize,
    failed: usize,
    bytes: u64,
    current: String,
    file_pct: f32,
    removed: usize,
}

fn emit<R: Runtime>(app: &AppHandle<R>, p: &SyncProgress) {
    let _ = app.emit("sync-progress", p.clone());
}

#[derive(serde::Deserialize)]
struct Entry {
    hash: String,
    deleted: bool,
}

/// Mac adalah sumber kebenaran: buku yang dihapus di Mac ikut tersembunyi atau terhapus di iPad.
fn mirror(manifest: &[Entry]) -> Result<usize, String> {
    let known: std::collections::HashMap<&str, bool> =
        manifest.iter().map(|e| (e.hash.as_str(), e.deleted)).collect();
    let c = db::open().map_err(|e| e.to_string())?;
    let rows: Vec<(i64, String, bool)> = {
        let mut q = c
            .prepare("SELECT id, hash, deleted_at IS NOT NULL FROM books WHERE pending = 0")
            .map_err(|e| e.to_string())?;
        let rows = q
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(|e| e.to_string())?;
        rows.filter_map(Result::ok).collect()
    };
    let mut removed = 0;
    for (id, hash, local_deleted) in rows {
        match known.get(hash.as_str()) {
            None => {
                books::purge_row(&c, id)?; // sudah dihapus permanen di Mac
                removed += 1;
            }
            Some(true) if !local_deleted => {
                c.execute("UPDATE books SET deleted_at = strftime('%s','now') WHERE id = ?1", [id])
                    .map_err(|e| e.to_string())?;
                removed += 1;
            }
            Some(false) if local_deleted => {
                c.execute("UPDATE books SET deleted_at = NULL WHERE id = ?1", [id])
                    .map_err(|e| e.to_string())?;
            }
            _ => {}
        }
    }
    Ok(removed)
}

fn parse(url: &str) -> Option<(String, String)> {
    let query = url.strip_prefix("leafbug://pair?")?;
    let get = |key: &str| {
        query
            .split('&')
            .filter_map(|p| p.split_once('='))
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
    };
    let ip: std::net::Ipv4Addr = get("h")?.parse().ok()?;
    let port: u16 = get("p")?.parse().ok()?;
    if !(ip.is_private() || ip.is_link_local()) {
        return None;
    }
    Some((format!("http://{ip}:{port}"), get("t")?))
}

async fn download<R: Runtime>(
    mut resp: reqwest::Response,
    progress: &mut SyncProgress,
    app: &AppHandle<R>,
) -> Result<Vec<u8>, String> {
    let len = resp.content_length();
    let mut buf = Vec::with_capacity(len.unwrap_or(0).min(256 << 20) as usize);
    let mut last = Instant::now();
    while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
        buf.extend_from_slice(&chunk);
        progress.bytes += chunk.len() as u64;
        if last.elapsed() > Duration::from_millis(80) {
            progress.file_pct = len.map_or(0.0, |l| (buf.len() as f32 / l as f32).min(1.0));
            emit(app, progress);
            last = Instant::now();
        }
    }
    Ok(buf)
}

#[tauri::command]
pub async fn sync_from_desktop<R: Runtime>(
    app: AppHandle<R>,
    url: String,
) -> Result<library::ImportReport, String> {
    let (base, token) = parse(&url).ok_or("This is not a Leafbug QR code")?;
    let mut progress = SyncProgress { stage: "connecting", ..Default::default() };
    emit(&app, &progress);

    let http = reqwest::Client::builder()
        .no_proxy()
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    // tells the Mac a sync is running; stops however this function ends
    struct Beat(tauri::async_runtime::JoinHandle<()>);
    impl Drop for Beat {
        fn drop(&mut self) {
            self.0.abort();
        }
    }
    let ping = http.post(format!("{base}/api/ping")).bearer_auth(&token);
    let beat = Beat(tauri::async_runtime::spawn(async move {
        loop {
            if let Some(p) = ping.try_clone() {
                let _ = p.send().await;
            }
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }));
    let fetch = |path: String| {
        let request = http.get(format!("{base}{path}")).bearer_auth(&token);
        async move { request.send().await?.error_for_status() }
    };

    // iPad books go to the Mac first, before the two libraries are compared
    let mut unsent: Vec<String> = Vec::new();
    let waiting = books::pending(&db::open().map_err(|e| e.to_string())?)?;
    for (info, path) in waiting {
        progress.stage = "lists";
        progress.current = "iPad books".into();
        emit(&app, &progress);
        let sent: Result<(), String> = async {
            let mut body = serde_json::to_vec(&info).map_err(|e| e.to_string())?;
            body.push(b'\n');
            body.extend(std::fs::read(db::resolve(path)).map_err(|e| e.to_string())?);
            http.post(format!("{base}/api/upload"))
                .bearer_auth(&token)
                .body(body)
                .send()
                .await
                .and_then(|r| r.error_for_status())
                .map_err(|e| e.to_string())?;
            let c = db::open().map_err(|e| e.to_string())?;
            c.execute("UPDATE books SET pending = 0 WHERE hash = ?1", [&info.hash]).map_err(|e| e.to_string())?;
            Ok(())
        }
        .await;
        if let Err(e) = sent {
            unsent.push(format!("{}: {e}", info.title));
        }
    }

    let books: Vec<Book> = fetch("/api/books".into())
        .await
        .map_err(|e| format!("Can't reach your Mac: {e}"))?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let manifest: Vec<Entry> = fetch("/api/manifest".into())
        .await
        .map_err(|e| format!("Can't sync with your Mac: {e}"))?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let mut report = library::ImportReport::default();
    let removed = mirror(&manifest)?;
    report.removed = removed as u32;
    report.failed.extend(unsent);
    progress.removed = removed;

    let tmp = db::data_dir().join("incoming");
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;

    progress.stage = "downloading";
    progress.total = books.len();
    emit(&app, &progress);

    for book in &books {
        progress.current = book.title.clone();
        progress.file_pct = 0.0;
        emit(&app, &progress);

        // Skip only if the file is really there; a missing file is fetched again.
        let found: Option<String> = db::open()
            .and_then(|c| {
                use rusqlite::OptionalExtension;
                c.query_row("SELECT path FROM books WHERE hash = ?1", [&book.hash], |r| r.get(0)).optional()
            })
            .map_err(|e| e.to_string())?;
        let repair = found.map(|p| std::path::PathBuf::from(db::resolve(p)));
        if repair.as_ref().is_some_and(|p| p.exists()) {
            report.skipped_duplicates += 1;
            progress.skipped += 1;
            progress.done += 1;
            emit(&app, &progress);
            continue;
        }

        let ext = if book.format == "pdf" { "pdf" } else { "epub" };
        let mut name = book.title.replace(['/', '\\'], "-");
        while name.len() > 180 {
            name.pop();
        }
        let part = tmp.join(format!("{name}.{ext}"));
        let result: Result<bool, String> = async {
            let mut tries = 0;
            let bytes = loop {
                let got = match fetch(format!("/api/books/{}/file", book.id)).await {
                    Ok(resp) => download(resp, &mut progress, &app).await,
                    Err(e) => Err(e.to_string()),
                };
                tries += 1;
                match got {
                    Ok(bytes) => break bytes,
                    Err(e) if tries >= 3 => return Err(e),
                    Err(_) => tokio::time::sleep(Duration::from_secs(1)).await,
                }
            };
            std::fs::write(&part, &bytes).map_err(|e| e.to_string())?;
            if crate::hashing::hash_file(&part).map_err(|e| e.to_string())? != book.hash {
                return Err("file does not match the Mac's copy".into());
            }
            let c = db::open().map_err(|e| e.to_string())?;
            library::import_one(&c, &part)
        }
        .await;
        let _ = std::fs::remove_file(&part);
        match result {
            Ok(true) => {
                report.added += 1;
                progress.added += 1;
            }
            Ok(false) => {
                report.skipped_duplicates += 1;
                progress.skipped += 1;
            }
            Err(e) => {
                report.failed.push(format!("{}: {e}", book.title));
                progress.failed += 1;
            }
        }
        progress.done += 1;
        progress.file_pct = 1.0;
        emit(&app, &progress);
    }

    // The Mac's details win, for new and existing books.
    let c = db::open().map_err(|e| e.to_string())?;
    for book in &books {
        c.execute(
            "UPDATE books SET title = ?1, author = ?2, added_at = ?3 WHERE hash = ?4",
            rusqlite::params![book.title, book.author, book.added_at, book.hash],
        )
        .map_err(|e| e.to_string())?;
    }

    // Want to Read goes both ways.
    progress.stage = "lists";
    progress.current = "Want to Read".into();
    emit(&app, &progress);
    let synced: Result<(), String> = async {
        let mine = books::want_list(&db::open().map_err(|e| e.to_string())?)?;
        let merged: Vec<books::Want> = http
            .post(format!("{base}/api/want"))
            .bearer_auth(&token)
            .json(&mine)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;
        books::merge_want(&db::open().map_err(|e| e.to_string())?, &merged)
    }
    .await;
    if let Err(e) = synced {
        report.failed.push(format!("Want to Read: {e}"));
    }

    // Favorites go both ways too.
    progress.stage = "lists";
    progress.current = "Favorites".into();
    emit(&app, &progress);
    let synced: Result<(), String> = async {
        let mine = books::fav_list(&db::open().map_err(|e| e.to_string())?)?;
        let merged: Vec<books::Fav> = http
            .post(format!("{base}/api/favorites"))
            .bearer_auth(&token)
            .json(&mine)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;
        books::merge_fav(&db::open().map_err(|e| e.to_string())?, &merged)
    }
    .await;
    if let Err(e) = synced {
        report.failed.push(format!("Favorites: {e}"));
    }

    // Finished goes both ways too.
    progress.stage = "lists";
    progress.current = "Finished".into();
    emit(&app, &progress);
    let synced: Result<(), String> = async {
        let mine = books::done_list(&db::open().map_err(|e| e.to_string())?)?;
        let merged: Vec<books::Done> = http
            .post(format!("{base}/api/finished"))
            .bearer_auth(&token)
            .json(&mine)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;
        books::merge_done(&db::open().map_err(|e| e.to_string())?, &merged)
    }
    .await;
    if let Err(e) = synced {
        report.failed.push(format!("Finished: {e}"));
    }

    // Reading positions go both ways too.
    progress.stage = "lists";
    progress.current = "Continue Reading".into();
    emit(&app, &progress);
    let synced: Result<(), String> = async {
        let mine = books::pos_list(&db::open().map_err(|e| e.to_string())?)?;
        let merged: Vec<books::Pos> = http
            .post(format!("{base}/api/progress"))
            .bearer_auth(&token)
            .json(&mine)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;
        books::merge_pos(&db::open().map_err(|e| e.to_string())?, &merged)
    }
    .await;
    if let Err(e) = synced {
        report.failed.push(format!("Continue Reading: {e}"));
    }

    // Collections go both ways too.
    progress.stage = "lists";
    progress.current = "Collections".into();
    emit(&app, &progress);
    let synced: Result<(), String> = async {
        let mine = books::shelves(&db::open().map_err(|e| e.to_string())?)?;
        let theirs: books::Shelves = http
            .post(format!("{base}/api/collections"))
            .bearer_auth(&token)
            .json(&mine)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;
        books::merge_shelves(&db::open().map_err(|e| e.to_string())?, &theirs)
    }
    .await;
    if let Err(e) = synced {
        report.failed.push(format!("Collections: {e}"));
    }

    // Reading stats go both ways too.
    progress.stage = "lists";
    progress.current = "Stats".into();
    emit(&app, &progress);
    let synced: Result<(), String> = async {
        let mine = books::reading(&db::open().map_err(|e| e.to_string())?)?;
        let theirs: books::Reading = http
            .post(format!("{base}/api/stats"))
            .bearer_auth(&token)
            .json(&mine)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;
        books::merge_reading(&db::open().map_err(|e| e.to_string())?, &theirs)
    }
    .await;
    if let Err(e) = synced {
        report.failed.push(format!("Stats: {e}"));
    }

    drop(beat);
    let outcome = if report.failed.is_empty() { "done" } else { "failed" };
    let _ = http.post(format!("{base}/api/{outcome}")).bearer_auth(&token).send().await;

    progress.stage = "done";
    progress.current.clear();
    emit(&app, &progress);
    Ok(report)
}
