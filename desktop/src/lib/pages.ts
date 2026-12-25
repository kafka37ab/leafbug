import { convertFileSrc } from "@tauri-apps/api/core";

let queue: Promise<unknown> = Promise.resolve();

// count one book at a time, in the background
export function countPages(id: number, path: string) {
  const key = `locations:${id}`;
  if (!/\.epub$/i.test(path)) return;
  queue = queue.then(async () => {
    if (localStorage.getItem(key)) return;
    const res = await fetch(convertFileSrc(path));
    if (!res.ok) throw new Error(`file not readable (${res.status})`);
    const { default: ePub } = await import("epubjs");
    const book = ePub(await res.arrayBuffer());
    try {
      await book.ready;
      await book.locations.generate(1600);
      localStorage.setItem(key, book.locations.save() as unknown as string);
    } finally {
      book.destroy();
    }
  }).catch(console.error);
}
