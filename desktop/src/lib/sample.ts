import type { Book } from "./types";

export type Sample = Pick<Book, "id" | "title" | "author" | "format" | "favorite"> & {
  want?: boolean;
  status: "none" | "want" | "finished";
  percent: number; // progres baca 0..100
  readAt?: number;
  addedAt?: number;
  image?: string; // file di static/covers
};

// [file, judul, penulis, format, persen]
const list: [string, string, string, "epub" | "pdf", number][] = [

];

// Favorit dan Want to Read di bawah ini karangan, untuk mengisi layar.
const favorites = [] as string[];
const wanted = [] as string[];

// TODO: ganti dengan api.listBooks() + api.getProgress()
export const sample: Sample[] = list.map(([file, title, author, format, percent], i) => ({
  id: list.length - i,
  title, author, format, percent,
  favorite: favorites.includes(file),
  status: percent === 100 ? "finished" : wanted.includes(file) ? "want" : "none",
  image: `/covers/${file}.jpg`,
}));

export function cover(t: string): string {
  let h = 0;
  for (const c of t) h = (h * 31 + c.charCodeAt(0)) % 360;
  return `linear-gradient(160deg, hsl(${h} 55% 42%), hsl(${h} 60% 24%))`;
}
