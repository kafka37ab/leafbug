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

  // ukuran huruf (EPUB) atau zoom (PDF) dalam persen, diingat per format
  let size = $state(100);
  let sizeKey = "fontSize";
  let applySize = () => {};
  function loadSize(key: string, fallback: number) {
    sizeKey = key;
    size = Number(localStorage.getItem(key)) || fallback;
    return size;
  }
  function changeSize(step: number) {
    size = Math.min(250, Math.max(70, size + step));
    localStorage.setItem(sizeKey, String(size));
    applySize();
  }

  // tata letak EPUB: dua halaman atau satu kolom lebar
  let layout = $state<"two" | "wide">(localStorage.getItem("layout") === "wide" ? "wide" : "two");
  let isEpub = $state(false);
  function setLayout(mode: "two" | "wide") {
    layout = mode;
    localStorage.setItem("layout", mode);
  }

  // Kembalikan tema aplikasi saat Reader ditutup.
  $effect(() => () => {
    delete document.documentElement.dataset.theme;
  });

  $effect(() => {
    const id = bookId;
    const mode = layout; // ganti tata letak = buka ulang di posisi tersimpan
    turn = null;
    applySize = () => {};
    status = "Opening…";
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
      // lanjutkan dari posisi terakhir
      const saved = await api.getProgress(id - IMPORTED).catch(() => null);
      const save = (locator: string, percent: number) =>
        api.saveProgress(id - IMPORTED, locator, percent).catch(console.error);

      if (/\.pdf$/i.test(path)) {
        const pdfjs = await import("pdfjs-dist");
        const worker = await import("pdfjs-dist/build/pdf.worker.min.mjs?url");
        pdfjs.GlobalWorkerOptions.workerSrc = worker.default;
        const doc = await pdfjs.getDocument({ data }).promise;
        let current = Math.min(doc.numPages, Math.max(1, Number(saved?.locator) || 1));
        let zoom = loadSize("pdfZoom", 100);
        const draw = async () => {
          const n = current;
          const page = await doc.getPage(n);
          const width = Math.min(box.clientWidth - 48, 900) * zoom / 100;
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
          save(String(n), n / doc.numPages);
        };
        const go = (step: number) => {
          current = Math.min(doc.numPages, Math.max(1, current + step));
          draw();
        };
        turn = { prev: () => go(-1), next: () => go(1) };
        const redraw = () => draw();
        applySize = () => { zoom = size; draw(); };
        window.addEventListener("resize", redraw);
        cleanup = () => { window.removeEventListener("resize", redraw); doc.destroy(); };
        await draw();
      } else {
        isEpub = true;
        const { default: ePub } = await import("epubjs");
        const book = ePub(data);
        // di tengah; lebar maksimum tergantung tata letak
        box.style.cssText = `width:100%;max-width:${mode === "two" ? 1400 : 960}px;justify-self:center;padding:24px 0;box-sizing:border-box`;
        const view = book.renderTo(box, { width: "100%", height: "100%", spread: mode === "two" ? "auto" : "none" });
        // warna halaman mengikuti tema aplikasi
        const paint = () => {
          const css = getComputedStyle(document.body);
          view.themes.override("color", css.color, true);
          view.themes.override("background", css.backgroundColor, true);
        };
        const themes = new MutationObserver(paint);
        themes.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
        cleanup = () => { themes.disconnect(); book.destroy(); };
        await book.ready;
        const chapters = (book.spine as unknown as { length: number }).length;
        let here = saved?.locator;
        view.on("relocated", (at: { start: { cfi: string; index: number } }) => {
          here = at.start.cfi;
          // perkiraan berdasarkan bab, bukan nomor halaman
          const percent = at.start.index / chapters;
          status = `Chapter ${at.start.index + 1} of ${chapters}`;
          save(at.start.cfi, percent);
        });
        view.on("keydown", key); // pintasan juga bekerja saat fokus di dalam halaman
        await view.display(saved?.locator).catch(() => view.display());
        paint();
        // huruf awal sedikit lebih besar dari bawaan buku
        view.hooks.content.register((c) => c.addStylesheetRules({ "p, div, span, li, a, blockquote, td": { "font-size": "1em !important" } }));
        view.themes.fontSize(`${loadSize("fontSize", 130)}%`);
        await view.display(here);
        applySize = () => {
          view.themes.fontSize(`${size}%`);
          view.display(here); // susun ulang halaman di posisi yang sama
        };
        turn = { prev: () => view.prev(), next: () => view.next() };
      }
    }

    open().catch((e) => (status = `Couldn't open this book: ${e}`));
    return () => {
      closed = true;
      cleanup();
    };
  });

  // geser trackpad: satu gerakan = satu halaman
  let moved = 0;
  let used = false;
  let usedAt = 0;
  let last = 0;
  let quiet: ReturnType<typeof setTimeout> | undefined;
  function wheel(e: WheelEvent) {
    if (!turn || !stage || e.ctrlKey) return;
    // gerakan selesai kalau trackpad diam sebentar (termasuk sisa momentum)
    clearTimeout(quiet);
    quiet = setTimeout(() => { moved = 0; used = false; last = 0; }, 120);
    const delta = Math.abs(e.deltaY) > Math.abs(e.deltaX) ? e.deltaY : e.deltaX;
    // PDF yang lebih tinggi dari layar digulir dulu; halaman berganti di ujungnya
    // momentum hanya melemah; kalau menguat lagi atau berbalik arah, itu geseran baru
    const size = Math.abs(delta);
    const fresh = size > 8 && (size > Math.abs(last) * 1.5 || delta * last < 0);
    last = delta;
    if (used && fresh && e.timeStamp - usedAt > 200) {
      used = false;
      moved = 0;
    }
    const room = delta > 0 ? stage.scrollHeight - stage.clientHeight - stage.scrollTop : stage.scrollTop;
    if (!isEpub && room > 1) {
      used = true;
      return;
    }
    e.preventDefault();
    if (used) return;
    moved += delta;
    if (Math.abs(moved) < 40) return;
    used = true;
    usedAt = e.timeStamp;
    // geser ke bawah = halaman berikutnya; ke samping tetap seperti membalik kertas
    const vertical = Math.abs(e.deltaY) > Math.abs(e.deltaX);
    // PDF yang sedang digulir: teruskan ke arah gulirnya, jangan dibalik
    const scrolls = !isEpub && stage.scrollHeight - stage.clientHeight > 1;
    if (vertical && !scrolls ? moved < 0 : moved > 0) turn.next();
    else turn.prev();
  }

  function key(e: KeyboardEvent) {
    // Command + / - seperti Apple Books
    if (e.metaKey && ["+", "=", "-", "_"].includes(e.key)) {
      e.preventDefault();
      if (turn) changeSize(e.key === "-" || e.key === "_" ? -10 : 10);
      return;
    }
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
    {#if isEpub}
      <button class={["layout", layout === "two" && "on"]} onclick={() => setLayout("two")}>Two pages</button>
      <button class={["layout", layout === "wide" && "on"]} onclick={() => setLayout("wide")}>Wide</button>
    {/if}
    <ReaderSettings />
  </header>
  <div class={["stage", isEpub && "epub"]} bind:this={stage} onwheel={wheel}></div>
</div>

<style>
  .reader { display: grid; grid-template-rows: auto 1fr; grid-template-columns: 100%; height: 100vh; }
  header { display: flex; align-items: center; gap: 12px; padding: 12px 16px 12px 84px; border-bottom: 1px solid var(--border); }
  header span { flex: 1; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  header .status { flex: none; max-width: 50%; }
  .stage { overflow: auto; min-height: 0; }
  .layout { color: var(--muted); }
  .layout.on { color: inherit; font-weight: 600; }
  /* gerakan trackpad di atas halaman EPUB diteruskan ke aplikasi, bukan ditelan iframe */
  .stage.epub :global(iframe) { pointer-events: none; }
</style>
