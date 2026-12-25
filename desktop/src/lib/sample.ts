import type { Book } from "./types";

export type Sample = Pick<Book, "id" | "title" | "author" | "format" | "favorite"> & {
  want?: boolean;
  status: "none" | "want" | "finished";
  percent: number; // progres baca 0..100
  image?: string; // file di static/covers
};

// [file, judul, penulis, format, persen]
const list: [string, string, string, "epub" | "pdf", number][] = [
  ["bionanotechnology", "Bionanotechnology: Emerging Applications of Bionanomaterials", "A. Barhoum et al.", "pdf", 0],
  ["nanomaterials", "Nanomaterials in Bionanotechnology", "R. P. Singh & K. R. Singh", "pdf", 0],
  ["vaxxers", "Vaxxers", "Sarah Gilbert & Catherine Green", "epub", 5],
  ["crack-in-creation", "A Crack in Creation", "Jennifer Doudna & Samuel Sternberg", "epub", 1],
  ["pfizer-papers", "The Pfizer Papers", "Naomi Wolf with Amy Kelly", "epub", 3],
  ["montessori-child", "The Montessori Child", "Simone Davies & Junnifa Uzodike", "epub", 1],
  ["montessori-home", "Teaching Montessori in the Home", "Elizabeth G. Hainstock", "epub", 8],
  ["power-of-habit", "The Power of Habit", "Charles Duhigg", "epub", 0],
  ["intelligent-investor", "The Intelligent Investor", "Benjamin Graham", "epub", 0],
  ["same-as-ever", "Same as Ever", "Morgan Housel", "epub", 0],
  ["let-them-theory", "The Let Them Theory", "Mel Robbins", "epub", 0],
  ["changing-world-order", "The Changing World Order", "Ray Dalio", "epub", 0],
  ["undoing-project", "The Undoing Project", "Michael Lewis", "epub", 1],
  ["predictably-irrational", "Predictably Irrational", "Dan Ariely", "epub", 5],
  ["grit", "Grit", "Angela Duckworth", "epub", 100],
  ["premonition", "The Premonition", "Michael Lewis", "epub", 1],
  ["big-short", "The Big Short", "Michael Lewis", "epub", 4],
  ["boomerang-meltdown", "Boomerang: The Meltdown Tour", "Michael Lewis", "epub", 0],
  ["new-new-thing", "The New New Thing", "Michael Lewis", "epub", 0],
  ["boomerang", "Boomerang: Travels in the New Third World", "Michael Lewis", "epub", 0],
  ["ugly-americans", "Ugly Americans", "Ben Mezrich", "epub", 2],
  ["once-upon-russia", "Once Upon a Time in Russia", "Ben Mezrich", "epub", 0],
  ["bitcoin-billionaires", "Bitcoin Billionaires", "Ben Mezrich", "epub", 0],
  ["busting-vegas", "Busting Vegas", "Ben Mezrich", "epub", 0],
  ["data-science-handbook", "The Data Science Handbook", "Field Cady", "pdf", 8],
  ["nanotechnology", "Nanotechnology: Principles and Practices", "Sulabha K. Kulkarni", "pdf", 1],
  ["cellular-immunology", "Cellular and Molecular Immunology", "Abbas, Lichtman & Pillai", "pdf", 1],
  ["essential-immunology", "Roitt's Essential Immunology", "Delves, Martin, Burton & Roitt", "pdf", 0],
  ["bioinformatics", "Bioinformatics", "David W. Mount", "pdf", 4],
  ["karps-cell-biology", "Karp's Cell Biology", "Janet Iwasa & Wallace Marshall", "pdf", 1],
  ["genentech", "Genentech", "Sally Smith Hughes", "epub", 1],
  ["never-split", "Never Split the Difference", "Chris Voss", "epub", 1],
];

// Favorit dan Want to Read di bawah ini karangan, untuk mengisi layar.
const favorites = ["grit", "big-short", "crack-in-creation"];
const wanted = ["power-of-habit", "same-as-ever", "bitcoin-billionaires"];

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
