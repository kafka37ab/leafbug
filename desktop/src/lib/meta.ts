import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { sample } from "./sample";
import { lib } from "./version.svelte";
import type { Book } from "./types";

let queue: Promise<unknown> = Promise.resolve();

const tidy = (s: unknown) =>
  String(s ?? "").replace(/â€™|â\u0080\u0099/g, "’").replace(/\s+/g, " ").trim();
const junk = (s: string) => !s || /^(untitled|unknown)|microsoft word|libgen|\.(pdf|epub|docx?|indd)$/i.test(s);
const flip = (a: string) => a.replace(/^([^,\s]+), ([^,;&]+)$/, "$2 $1");

function fromName(name: string) {
  const s = tidy(name)
    .replace(/\s*-\s*(libgen|z-lib)[^-]*$/i, "")
    .replace(/\s*\([^()]*\)\s*$/, "")
    .replace(/\s*_ /g, ": ");
  const [first, ...rest] = s.split(" - ");
  return rest.length ? { author: first, title: rest.join(" - ") } : { author: "", title: s };
}

async function inside(path: string): Promise<{ title?: unknown; author?: unknown }> {
  const res = await fetch(convertFileSrc(path));
  if (!res.ok) throw new Error(`file not readable (${res.status})`);
  const data = await res.arrayBuffer();
  if (/\.pdf$/i.test(path)) {
    const pdfjs = await import("pdfjs-dist");
    const worker = await import("pdfjs-dist/build/pdf.worker.min.mjs?url");
    pdfjs.GlobalWorkerOptions.workerSrc = worker.default;
    const doc = await pdfjs.getDocument({ data }).promise;
    const info = (await doc.getMetadata()).info as { Title?: string; Author?: string };
    doc.destroy();
    return { title: info.Title, author: info.Author };
  }
  const { default: ePub } = await import("epubjs");
  const book = ePub(data);
  try {
    const m = await book.loaded.metadata;
    return { title: m.title, author: m.creator };
  } finally {
    book.destroy();
  }
}

export function fixMeta(b: Book) {
  const done = `meta:${b.hash}`;
  queue = queue.then(async () => {
    if (localStorage.getItem(done)) return;
    const found = await inside(b.path);
    const guess = fromName(b.title);
    const title = junk(tidy(found.title)) ? guess.title : tidy(found.title);
    const author = flip(junk(tidy(found.author)) ? tidy(b.author) || guess.author : tidy(found.author));
    await invoke("set_meta", { id: b.id, title, author });
    b.title = title;
    b.author = author;
    const entry = sample.find((s) => s.title !== title && s.id === 1_000_000 + b.id);
    if (entry) Object.assign(entry, { title, author });
    lib.v++;
    localStorage.setItem(done, "1");
  }).catch(console.error);
}
