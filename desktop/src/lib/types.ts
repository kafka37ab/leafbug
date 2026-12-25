export interface Book {
  id: number;
  hash: string;
  title: string;
  author: string | null;
  format: "epub" | "pdf";
  path: string;
  favorite: boolean;
  want: boolean;
  added_at: number;
}

export interface Progress {
  book_id: number;
  locator: string; // EPUB: CFI, PDF: nomor halaman
  percent: number; // 0..1
  updated_at: number;
}

export interface Annotation {
  id: number;
  book_id: number;
  kind: "highlight" | "note" | "bookmark";
  locator: string;
  text: string | null;
  note: string | null;
  color: string | null;
  created_at: number;
}

export interface Collection {
  id: number;
  name: string;
  book_ids: number[];
}

export interface ImportReport {
  added: number;
  skipped_duplicates: number;
  removed?: number;
  failed: string[];
}

export interface SessionInfo {
  url: string;
  qr_svg: string;
}
