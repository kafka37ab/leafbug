import { api } from "./api";
import { IMPORTED } from "./imported";
import type { Sample } from "./sample";

const changed = $state<Record<number, boolean>>({});

export const isWant = (b: Sample) => changed[b.id] ?? (b.want || b.status === "want");

export function toggleWant(b: Sample) {
  const value = !isWant(b);
  changed[b.id] = value;
  if (b.id >= IMPORTED) api.setWant(b.id - IMPORTED, value).catch(console.error);
}
