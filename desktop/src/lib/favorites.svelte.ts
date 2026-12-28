import { api } from "./api";
import { IMPORTED } from "./imported";
import type { Sample } from "./sample";

const changed = $state<Record<number, boolean>>({});

export const isFav = (b: Sample) => changed[b.id] ?? b.favorite;

export function toggleFav(b: Sample) {
  const value = !isFav(b);
  changed[b.id] = value;
  if (b.id >= IMPORTED) api.setFavorite(b.id - IMPORTED, value).catch(console.error);
}

/** A value that arrived from a sync. */
export const applyFav = (id: number, value: boolean) => (changed[id] = value);
