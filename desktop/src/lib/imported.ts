import { api } from "./api";
import { loadFinished } from "./finished";
import { applyFav, isFav } from "./favorites.svelte";
import { listen } from "@tauri-apps/api/event";
import { applyWant, isWant } from "./want.svelte";
import { fixMeta } from "./meta";
import { coverFor } from "./covers";
import { countPages } from "./pages";
import { sample, type Sample } from "./sample";
import { lib } from "./version.svelte";

// id buku asli digeser agar tidak bentrok dengan buku contoh
export const IMPORTED = 1_000_000;

/** Samakan daftar dengan database: buku baru masuk, buku yang dihapus keluar. Kembalikan yang baru masuk. */
export async function syncImported(): Promise<Sample[]> {
  const fresh: Sample[] = [];
  const books = await api.listBooks();
  let changed = false;

  const live = new Set(books.map((b) => IMPORTED + b.id));
  for (let i = sample.length - 1; i >= 0; i--) {
    if (sample[i].id >= IMPORTED && !live.has(sample[i].id)) {
      sample.splice(i, 1);
      changed = true;
    }
  }

  for (const b of books) {
    const id = IMPORTED + b.id;
    countPages(id, b.path);
    fixMeta(b);
    const has = () => sample.some((s) => s.id === id);
    const old = sample.find((s) => s.id === id);
    if (old) {
      const pos = await api.getProgress(b.id).catch(() => null);
      const readAt = Number(pos?.updated_at ?? 0);
      if (pos && old.readAt !== readAt) {
        old.percent = Math.round(pos.percent * 100);
        old.readAt = readAt;
        changed = true;
      }
      if (isFav(old) !== b.favorite) {
        old.favorite = b.favorite;
        applyFav(id, b.favorite);
        changed = true;
      }
      if (isWant(old) !== b.want) {
        old.want = b.want;
        applyWant(id, b.want);
        changed = true;
      }
      if (old.title !== b.title || old.author !== (b.author ?? "")) {
        old.title = b.title;
        old.author = b.author ?? "";
        changed = true;
      }
      continue;
    }
    const image = await coverFor(b.hash, b.path).catch(() => undefined);
    const p = await api.getProgress(b.id).catch(() => null);
    if (has()) continue; // sudah dimasukkan oleh sync lain
    const entry: Sample = {
      id, title: b.title, author: b.author ?? "", format: b.format,
      favorite: b.favorite, want: b.want, addedAt: b.added_at, status: "none", percent: Math.round((p?.percent ?? 0) * 100), readAt: Number(p?.updated_at ?? 0), image,
    };
    sample.push(entry);
    fresh.push(entry);
    changed = true;
  }
  await loadFinished();
  if (changed) lib.v++;
  return fresh;
}

// Mac: the iPad just sent its Want to Read changes.
if (typeof window !== "undefined") listen("want-changed", () => syncImported().catch(console.error));
