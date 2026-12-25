import { convertFileSrc } from "@tauri-apps/api/core";
import { api } from "./api";

// Sampul disimpan di IndexedDB supaya hanya dibuat sekali per buku.
function store(mode: IDBTransactionMode): Promise<IDBObjectStore> {
  return new Promise((resolve, reject) => {
    const open = indexedDB.open("leafbug", 1);
    open.onupgradeneeded = () => open.result.createObjectStore("covers");
    open.onsuccess = () => resolve(open.result.transaction("covers", mode).objectStore("covers"));
    open.onerror = () => reject(open.error);
  });
}

function done<T>(req: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

function shrink(source: CanvasImageSource, w: number, h: number): string {
  if (!w || !h) [w, h] = [400, 600]; // sampul SVG sering tanpa ukuran bawaan
  const canvas = document.createElement("canvas");
  canvas.width = 400;
  canvas.height = Math.round((400 * h) / w);
  const g = canvas.getContext("2d")!;
  g.fillStyle = "#fff";
  g.fillRect(0, 0, canvas.width, canvas.height);
  g.drawImage(source, 0, 0, canvas.width, canvas.height);
  return canvas.toDataURL("image/jpeg", 0.85);
}

async function extract(path: string): Promise<string | undefined> {
  const res = await fetch(convertFileSrc(path));
  if (!res.ok) throw new Error(`file not readable (${res.status})`);
  const data = await res.arrayBuffer();

  if (/\.pdf$/i.test(path)) {
    const pdfjs = await import("pdfjs-dist");
    const worker = await import("pdfjs-dist/build/pdf.worker.min.mjs?url");
    pdfjs.GlobalWorkerOptions.workerSrc = worker.default;
    const doc = await pdfjs.getDocument({ data }).promise;
    try {
      const page = await doc.getPage(1);
      const viewport = page.getViewport({ scale: 400 / page.getViewport({ scale: 1 }).width });
      const canvas = document.createElement("canvas");
      canvas.width = viewport.width;
      canvas.height = viewport.height;
      await page.render({ canvasContext: canvas.getContext("2d")!, viewport }).promise;
      return shrink(canvas, canvas.width, canvas.height);
    } finally {
      doc.destroy();
    }
  }

  const { default: ePub } = await import("epubjs");
  const book = ePub(data);
  try {
    const url = await book.coverUrl();
    if (!url) return;
    const img = new Image();
    img.src = url;
    await img.decode();
    return shrink(img, img.naturalWidth, img.naturalHeight);
  } finally {
    book.destroy();
  }
}

// Hasil canvas yang kosong ("data:,") tidak boleh dianggap sampul.
const valid = (v?: string) => !!v && v.startsWith("data:image/") && v.length > 500;

export async function coverFor(hash: string, path: string): Promise<string | undefined> {
  // cover.jpg ada di folder yang sama dengan file bukunya
  const file = convertFileSrc(path.replace(/[^/]+$/, "cover.jpg"));
  if (await fetch(file).then((r) => r.ok, () => false)) return file;

  const keep = async (image: string) => {
    const bytes = new Uint8Array(await (await fetch(image)).arrayBuffer());
    await api.saveCover(hash, Array.from(bytes)).catch(console.error);
  };
  try {
    const saved = await done<string | undefined>((await store("readonly")).get(hash));
    if (valid(saved)) {
      await keep(saved!);
      return saved;
    }
    const timeout = new Promise<undefined>((r) => setTimeout(r, 15000));
    const image = await Promise.race([extract(path), timeout]);
    const good = valid(image) ? image : undefined;
    if (good) {
      await done((await store("readwrite")).put(good, hash));
      await keep(good);
    }
    return good;
  } catch (e) {
    console.error("cover failed:", path, e);
  }
}
