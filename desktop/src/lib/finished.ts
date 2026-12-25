import { lib } from "./version.svelte";

export const isFinished = (id: number) => localStorage.getItem(`finished:${id}`) !== null;

export function markFinished(id: number) {
  if (isFinished(id)) return;
  localStorage.setItem(`finished:${id}`, new Date().toISOString());
  lib.v++;
}
