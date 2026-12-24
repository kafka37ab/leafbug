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
            .prepare("SELECT id, hash, deleted_at IS NOT NULL FROM books")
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
        .build()
        .map_err(|e| e.to_string())?;
    let fetch = |path: String| {
        let request = http.get(format!("{base}{path}")).bearer_auth(&token);
        async move { request.send().await?.error_for_status() }
    };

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
    progress.removed = removed;

    let tmp = db::data_dir().join("incoming");
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let dir = db::library_dir().join("Books");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    progress.stage = "downloading";
    progress.total = books.len();
    emit(&app, &progress);

    for book in books {
        progress.current = book.title.clone();
        progress.file_pct = 0.0;
        emit(&app, &progress);

        let have: i64 = db::open()
            .and_then(|c| {
                c.query_row("SELECT COUNT(*) FROM books WHERE hash = ?1", [&book.hash], |r| r.get(0))
            })
            .map_err(|e| e.to_string())?;
        if have > 0 {
            report.skipped_duplicates += 1;
            progress.skipped += 1;
            progress.done += 1;
            emit(&app, &progress);
            continue;
        }

        let ext = if book.format == "pdf" { "pdf" } else { "epub" };
        let name = book.title.replace(['/', '\\'], "-");
        let part = tmp.join(format!("{name}.{ext}"));
        let result = async {
            let resp = fetch(format!("/api/books/{}/file", book.id))
                .await
                .map_err(|e| e.to_string())?;
            let bytes = download(resp, &mut progress, &app).await?;
            std::fs::write(&part, &bytes).map_err(|e| e.to_string())?;
            let c = db::open().map_err(|e| e.to_string())?;
            library::import_one(&c, &part, &dir)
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

    progress.stage = "done";
    progress.current.clear();
    emit(&app, &progress);
    Ok(report)
}
