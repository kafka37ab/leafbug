# Leafbug
Book Reader (EPUB & PDF) — Codeplay.

- `desktop/` : Tauri v2 + Rust + Svelte (Mac/Windows)
- `ios/LeafbugCompanion/` : SwiftUI companion (kirim buku & sinkron progres via Wi-Fi lokal)
- `website/` : landing page
- `mockup/` : mockup UI statis
- `docs/` : catatan produk & arsitektur

## Menjalankan (desktop)
```bash
cd desktop
npm install
npm run tauri icon path/ke/logo.png   # sekali saja, membuat src-tauri/icons
npm run tauri dev
```
