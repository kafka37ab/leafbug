// Pembungkus invoke() ke command Rust. Satu tempat agar mudah dilacak.
import { invoke } from "@tauri-apps/api/core";
import type { Annotation, Book, Collection, ImportReport, Progress, SessionInfo } from "./types";

export const api = {
  // books
  listBooks: () => invoke<Book[]>("list_books"),
  bookCover: (id: number) => invoke<string | null>("book_cover", { id }),
  saveCover: (hash: string, bytes: number[]) => invoke<void>("save_cover", { hash, bytes }),
  setWant: (id: number, value: boolean) => invoke<void>("set_want", { id, value }),
  bookOpen: (id: number) => invoke<string>("book_open", { id }),
  getFavorites: () => invoke<number[]>("get_favorites"),
  setFinished: (id: number, value: boolean) => invoke<void>("set_finished", { id, value }),
  finishedMarks: () => invoke<[number, boolean, number][]>("finished_marks"),
  setFavorite: (id: number, value: boolean) => invoke<void>("set_favorite", { id, value }),
  deleteBook: (id: number) => invoke<void>("delete_book", { id }),
  getDeleted: () => invoke<Book[]>("get_deleted"),
  recoverBook: (id: number) => invoke<void>("recover_book", { id }),
  purgeBook: (id: number) => invoke<void>("purge_book", { id }),

  // library
  importBooks: (paths: string[]) => invoke<ImportReport>("import_books", { paths }),
  scanFolder: (path: string) => invoke<ImportReport>("scan_folder", { path }),

  // collections
  collectionsList: () => invoke<Collection[]>("collections_list"),
  collectionCreate: (name: string, bookIds: number[]) =>
    invoke<Collection>("collection_create", { name, bookIds }),
  collectionRename: (id: number, name: string) => invoke<void>("collection_rename", { id, name }),
  collectionDelete: (id: number) => invoke<void>("collection_delete", { id }),
  collectionEdit: (id: number, bookIds: number[]) => invoke<void>("collection_edit", { id, bookIds }),

  // progress
  getProgress: (bookId: number) => invoke<Progress | null>("get_progress", { bookId }),
  saveProgress: (bookId: number, locator: string, percent: number) =>
    invoke<void>("save_progress", { bookId, locator, percent }),
  listRecent: (limit: number) => invoke<Book[]>("list_recent", { limit }),

  // reading stats
  recordReading: (bookId: number, seconds: number, page: number | null) =>
    invoke<void>("record_reading", { bookId, seconds, page }),
  getStats: () => invoke<{ days: { day: string; seconds: number }[]; pages: number }>("get_stats"),

  // annotations
  listAnnotations: (bookId: number | null) => invoke<Annotation[]>("list_annotations", { bookId }),
  addAnnotation: (a: Omit<Annotation, "id" | "created_at">) => invoke<Annotation>("add_annotation", { a }),
  deleteAnnotation: (id: number) => invoke<void>("delete_annotation", { id }),

  // transfer iOS
  isMobile: () => invoke<boolean>("is_mobile"),
  syncFromDesktop: (url: string) => invoke<ImportReport>("sync_from_desktop", { url }),
  startSession: () => invoke<SessionInfo>("start_session"),
  sessionStatus: () => invoke<string>("session_status"),
};
