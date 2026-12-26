import { sample } from "./sample";
import { lib } from "./version.svelte";

export const isFinished = (id: number) => localStorage.getItem(`finished:${id}`) !== null;

export function touch(id: number, percent: number) {
  const b = sample.find((s) => s.id === id);
  if (!b) return;
  b.percent = Math.round(percent * 100);
  b.readAt = Math.floor(Date.now() / 1000);
  lib.v++;
}

export function unmarkFinished(id: number) {
  localStorage.removeItem(`finished:${id}`);
  lib.v++;
}

export function markFinished(id: number) {
  if (isFinished(id)) return;
  localStorage.setItem(`finished:${id}`, new Date().toISOString());
  lib.v++;
}
