import { api } from "./api";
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
    if (has()) continue;
    const image = await coverFor(b.hash, b.path);
    const p = await api.getProgress(b.id).catch(() => null);
    if (has()) continue; // sudah dimasukkan oleh sync lain
    const entry: Sample = {
      id, title: b.title, author: b.author ?? "", format: b.format,
      favorite: b.favorite, want: b.want, status: "none", percent: Math.round((p?.percent ?? 0) * 100), readAt: Number(p?.updated_at ?? 0), image,
    };
    sample.push(entry);
    fresh.push(entry);
    changed = true;
  }
  if (changed) lib.v++;
  return fresh;
}
