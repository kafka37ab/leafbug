// iPad: ambil buku dari desktop memakai alamat di dalam QR.
use crate::{books::Book, db, library};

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

#[tauri::command]
pub async fn sync_from_desktop(url: String) -> Result<library::ImportReport, String> {
    let (base, token) = parse(&url).ok_or("This is not a Leafbug QR code")?;
    let http = reqwest::Client::builder()
        .no_proxy()
        .connect_timeout(std::time::Duration::from_secs(10))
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

    let tmp = db::data_dir().join("incoming");
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let dir = db::library_dir().join("Books");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let mut report = library::ImportReport::default();
    for book in books {
        let have: i64 = db::open()
            .and_then(|c| {
                c.query_row("SELECT COUNT(*) FROM books WHERE hash = ?1", [&book.hash], |r| r.get(0))
            })
            .map_err(|e| e.to_string())?;
        if have > 0 {
            report.skipped_duplicates += 1;
            continue;
        }
        let ext = if book.format == "pdf" { "pdf" } else { "epub" };
        let name = book.title.replace(['/', '\\'], "-");
        let part = tmp.join(format!("{name}.{ext}"));
        let result = async {
            let bytes = fetch(format!("/api/books/{}/file", book.id))
                .await
                .map_err(|e| e.to_string())?
                .bytes()
                .await
                .map_err(|e| e.to_string())?;
            std::fs::write(&part, &bytes).map_err(|e| e.to_string())?;
            let c = db::open().map_err(|e| e.to_string())?;
            library::import_one(&c, &part, &dir)
        }
        .await;
        let _ = std::fs::remove_file(&part);
        match result {
            Ok(true) => report.added += 1,
            Ok(false) => report.skipped_duplicates += 1,
            Err(e) => report.failed.push(format!("{}: {e}", book.title)),
        }
    }
    Ok(report)
}
