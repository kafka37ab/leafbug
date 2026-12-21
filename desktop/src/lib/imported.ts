import { api } from "./api";
import { coverFor } from "./covers";
import { sample, type Sample } from "./sample";

// id buku asli digeser agar tidak bentrok dengan buku contoh
export const IMPORTED = 1_000_000;

/** Masukkan buku dari database ke daftar; kembalikan yang baru masuk. */
export async function syncImported(): Promise<Sample[]> {
  const fresh: Sample[] = [];
  for (const b of await api.listBooks()) {
    const id = IMPORTED + b.id;
    const has = () => sample.some((s) => s.id === id);
    if (has()) continue;
    const image = await coverFor(b.hash, b.path);
    if (has()) continue; // sudah dimasukkan oleh sync lain
    const entry: Sample = {
      id, title: b.title, author: b.author ?? "", format: b.format,
      favorite: b.favorite, status: "none", percent: 0, image,
    };
    sample.push(entry);
    fresh.push(entry);
  }
  return fresh;
}
