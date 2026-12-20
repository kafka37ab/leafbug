# Arsitektur

## Pemetaan dari Everlast
| Everlast | Leafbug | Catatan |
|---|---|---|
| photos.rs | books.rs | daftar, cover, favorit, sampah |
| hashing.rs | hashing.rs | SHA-256 untuk deteksi duplikat |
| albums.rs | collections.rs | koleksi/rak buku |
| days.rs, people.rs | (dihapus) | tidak relevan |
| (baru) | progress.rs, annotations.rs | progres baca, highlight |
| (baru) | library.rs | impor file & pindai folder |
| server.rs | server.rs | axum: terima buku dari iPhone |
| Offload.svelte | Import.svelte | impor buku |
| Albums.svelte | Collections.svelte | |
| JustAdded/Featured | ContinueReading.svelte | |
| Memories.svelte | Highlights.svelte | |
| leaflet, d3, topojson, world-atlas | (dihapus) | peta tidak dipakai |
| tract-onnx, faces.swift | (dihapus) | |

## Renderer
- EPUB: `epubjs` di webview. PDF: `pdfjs-dist`.
- Rust hanya mengurus file, metadata, database, dan server transfer.

## Data
- Buku disalin ke `~/Documents/Leafbug/` (asset protocol hanya mengizinkan folder ini).
- Database SQLite: `~/Library/Application Support/Leafbug/leafbug.db`.
- Tabel: `books`, `collections`, `collection_books`, `progress`, `annotations`.

## Transfer iOS → desktop
Desktop menampilkan QR `leafbug://pair?h=<ip>&p=<port>&t=<token>`.
Endpoint (POST): `/api/hello`, `/api/upload`, `/api/progress`, `/api/finish`.
