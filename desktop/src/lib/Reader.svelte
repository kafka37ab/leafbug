<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import ReaderSettings from "./ReaderSettings.svelte";
  import { api } from "./api";
  import { sample } from "./sample";
  import { IMPORTED } from "./imported";
  let { bookId, onclose }: { bookId: number; onclose: () => void } = $props();

  const name = $derived(sample.find((b) => b.id === bookId)?.title ?? "");
  let stage = $state<HTMLDivElement>();
  let status = $state("Opening…");
  let turn = $state<{ prev: () => void; next: () => void } | null>(null);

  // Kembalikan tema aplikasi saat Reader ditutup.
  $effect(() => () => {
    delete document.documentElement.dataset.theme;
  });

  $effect(() => {
    const id = bookId;
    let closed = false;
    let cleanup = () => {};

    async function open() {
      if (id < IMPORTED) {
        status = "This is a sample cover, so there is no file to read.";
        return;
      }
      const path = await api.bookOpen(id - IMPORTED);
      const res = await fetch(convertFileSrc(path));
      if (!res.ok) throw new Error(`file not readable (${res.status})`);
      const data = await res.arrayBuffer();
      if (closed || !stage) return;
      const box = stage;

      if (/\.pdf$/i.test(path)) {
        const pdfjs = await import("pdfjs-dist");
        const worker = await import("pdfjs-dist/build/pdf.worker.min.mjs?url");
        pdfjs.GlobalWorkerOptions.workerSrc = worker.default;
        const doc = await pdfjs.getDocument({ data }).promise;
        let current = 1;
        const draw = async () => {
          const n = current;
          const page = await doc.getPage(n);
          const width = Math.min(box.clientWidth - 48, 900);
          const scale = (width / page.getViewport({ scale: 1 }).width) * devicePixelRatio;
          const viewport = page.getViewport({ scale });
          const canvas = document.createElement("canvas");
          canvas.width = viewport.width;
          canvas.height = viewport.height;
          canvas.style.cssText = `display:block;margin:24px auto;width:${width}px`;
          await page.render({ canvasContext: canvas.getContext("2d")!, viewport }).promise;
          if (n !== current || closed) return;
          box.replaceChildren(canvas);
          box.scrollTop = 0;
          status = `Page ${n} of ${doc.numPages}`;
        };
        const go = (step: number) => {
          current = Math.min(doc.numPages, Math.max(1, current + step));
          draw();
        };
        turn = { prev: () => go(-1), next: () => go(1) };
        cleanup = () => { doc.destroy(); };
        await draw();
      } else {
        const { default: ePub } = await import("epubjs");
        const book = ePub(data);
        box.style.background = "#fff";
        const view = book.renderTo(box, { width: "100%", height: "100%" });
        cleanup = () => book.destroy();
        await view.display();
        turn = { prev: () => view.prev(), next: () => view.next() };
        status = "";
      }
    }

    open().catch((e) => (status = `Couldn't open this book: ${e}`));
    return () => {
      closed = true;
      cleanup();
    };
  });

  function key(e: KeyboardEvent) {
    if (e.key === "ArrowLeft") turn?.prev();
    if (e.key === "ArrowRight") turn?.next();
  }
</script>

<svelte:window onkeydown={key} />

<div class="reader">
  <header data-tauri-drag-region>
    <button onclick={onclose}>← Back</button>
    <span>{name}</span>
    <span class="status">{status}</span>
    {#if turn}
      <button onclick={() => turn?.prev()} aria-label="Previous page">‹</button>
      <button onclick={() => turn?.next()} aria-label="Next page">›</button>
    {/if}
    <ReaderSettings />
  </header>
  <div class="stage" bind:this={stage}></div>
</div>

<style>
  .reader { display: grid; grid-template-rows: auto 1fr; grid-template-columns: 100%; height: 100vh; }
  header { display: flex; align-items: center; gap: 12px; padding: 12px 16px 12px 84px; border-bottom: 1px solid var(--border); }
  header span { flex: 1; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  header .status { flex: none; max-width: 50%; }
  .stage { overflow: auto; min-height: 0; }
</style>
