import type { Book } from "./types";

export type Sample = Pick<Book, "id" | "title" | "author" | "format" | "favorite"> & {
  status: "none" | "want" | "finished";
  percent: number; // progres baca 0..100
};

// TODO: ganti dengan api.listBooks() + api.getProgress()
export const sample: Sample[] = [
  { id: 1, title: "The Quiet Garden", author: "A. Rahman", format: "epub", favorite: true, status: "none", percent: 42 },
  { id: 2, title: "Notes on Light", author: "B. Santoso", format: "pdf", favorite: false, status: "want", percent: 0 },
  { id: 3, title: "Field Guide to Insects", author: "C. Wijaya", format: "epub", favorite: false, status: "finished", percent: 100 },
  { id: 4, title: "A Short History of Maps", author: "D. Putri", format: "epub", favorite: true, status: "none", percent: 18 },
  { id: 5, title: "Cooking with Fire", author: "E. Hartono", format: "pdf", favorite: false, status: "none", percent: 71 },
  { id: 6, title: "The Long Way Home", author: "F. Lestari", format: "epub", favorite: false, status: "want", percent: 0 },
  { id: 7, title: "Machines and Minds", author: "G. Pratama", format: "pdf", favorite: false, status: "finished", percent: 100 },
  { id: 8, title: "Rivers of the Archipelago", author: "H. Kusuma", format: "epub", favorite: false, status: "none", percent: 5 },
];

export function cover(t: string): string {
  let h = 0;
  for (const c of t) h = (h * 31 + c.charCodeAt(0)) % 360;
  return `linear-gradient(160deg, hsl(${h} 55% 42%), hsl(${h} 60% 24%))`;
}
