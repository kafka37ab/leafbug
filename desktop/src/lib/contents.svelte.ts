import { api } from "./api";
import { IMPORTED } from "./imported";

// Isi tiap koleksi (id buku di UI). Kunci negatif = koleksi contoh, hanya di memori.
export const contents = $state<Record<number, number[]>>({});

// Di database: buku impor = id database, buku contoh = -id (supaya tidak bentrok)
const toUi = (n: number) => (n > 0 ? IMPORTED + n : -n);
const toDb = (n: number) => (n >= IMPORTED ? n - IMPORTED : -n);

export async function loadCollections() {
  for (const c of await api.collectionsList()) contents[c.id] = c.book_ids.map(toUi);
}

export async function addToCollection(key: number, ids: number[]) {
  const next = [...new Set([...(contents[key] ?? []), ...ids])];
  if (key > 0) await api.collectionEdit(key, next.map(toDb));
  contents[key] = next;
}

export async function removeFromCollection(key: number, ids: number[]) {
  const next = (contents[key] ?? []).filter((id) => !ids.includes(id));
  if (key > 0) await api.collectionEdit(key, next.map(toDb));
  contents[key] = next;
}
