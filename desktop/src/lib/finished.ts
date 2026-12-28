import { api } from "./api";
import { IMPORTED } from "./imported";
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
  save(id, false);
  lib.v++;
}

export function markFinished(id: number) {
  if (isFinished(id)) return;
  localStorage.setItem(`finished:${id}`, new Date().toISOString());
  save(id, true);
  lib.v++;
}

function save(id: number, value: boolean) {
  if (id >= IMPORTED) api.setFinished(id - IMPORTED, value).catch(console.error);
}

/** Match the screen to the database. Marks made before syncing existed are saved to it. */
export async function loadFinished() {
  for (const [id, done, at] of await api.finishedMarks()) {
    const key = `finished:${IMPORTED + id}`;
    const here = localStorage.getItem(key) !== null;
    if (at === 0 && here) {
      await api.setFinished(id, true);
      continue;
    }
    if (done === here) continue;
    if (done) localStorage.setItem(key, new Date(at).toISOString());
    else localStorage.removeItem(key);
    lib.v++;
  }
}
