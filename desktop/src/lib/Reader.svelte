<script lang="ts">
  import { markFinished, touch } from "./finished";
  import { untrack } from "svelte";
  import { convertFileSrc } from "@tauri-apps/api/core";
  import Toolbar from "./Toolbar.svelte";
  import { api } from "./api";
  import { sample } from "./sample";
  import { IMPORTED } from "./imported";
  let { bookId, onclose }: { bookId: number; onclose: () => void } = $props();

  const name = $derived(sample.find((b) => b.id === bookId)?.title ?? "");
  let stage = $state<HTMLDivElement>();
  let pageNo = $state(1);
  let pages = $state(0);
  let seek: (n: number) => unknown = () => {};
  let drag = $state<number | null>(null);
  let held = false;
  let busy = false;
  let turned = false;
  // one page render at a time, always catching up to the latest slider position
  async function scrub(v: number) {
    turned = false;
    drag = v;
    held = true;
    if (busy) return;
    busy = true;
    try {
      let done: number | undefined;
      while (drag !== null && drag !== done) {
        done = drag;
        await seek(done);
      }
    } finally {
      busy = false;
      if (!held) drag = null;
    }
  }
  let chapterText = $state("");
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
  let layout = $state<"two" | "wide" | "scroll">((localStorage.getItem("layout") as "two" | "wide" | "scroll" | null) ?? "two");
  let isEpub = $state(false);
  let switchLayout: (m: "two" | "wide" | "scroll") => unknown = () => {};
  function setLayout(mode: "two" | "wide" | "scroll") {
    layout = mode;
    localStorage.setItem("layout", mode);
    switchLayout(mode);
  }

  // reading stats: time counts while the window is focused and used in the last 5 minutes;
  // a page counts after 5 seconds on screen
  let lastActive = Date.now();
  const active = () => (lastActive = Date.now());
  $effect(() => {
    const id = bookId - IMPORTED;
    let unsent = 0, shown = 0, onPage = 0;
    const send = (page: number | null) => {
      api.recordReading(id, unsent, page).catch(console.error);
      unsent = 0;
    };
    active();
    const timer = setInterval(() => {
      if (!turn || document.hidden || !document.hasFocus() || Date.now() - lastActive > 300_000) return;
      unsent++;
      if (pageNo !== shown) { shown = pageNo; onPage = 0; }
      if (pages && ++onPage === 5) send(pageNo);
      else if (unsent >= 10) send(null);
    }, 1000);
    return () => {
      clearInterval(timer);
      if (unsent) send(null);
    };
  });

  // Kembalikan tema aplikasi saat Reader ditutup.
  $effect(() => () => {
    delete document.documentElement.dataset.theme;
  });

  $effect(() => {
    const id = bookId;
    const mode = untrack(() => layout);
    switchLayout = () => {};
    turn = null;
    turned = false;
    pages = 0;
    chapterText = "";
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
        (touch(id, percent), api.saveProgress(id - IMPORTED, locator, percent).catch(console.error));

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
          pages = doc.numPages;
          pageNo = n;
          seek = (v) => { current = v; return draw(); };
          save(String(n), n / doc.numPages);
          if (turned && n === doc.numPages) markFinished(id);
        };
        const go = (step: number) => {
          current = Math.min(doc.numPages, Math.max(1, current + step));
          draw();
        };
        turn = { prev: () => { turned = false; go(-1); }, next: () => { turned = current < doc.numPages; go(1); } };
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
        box.style.cssText = "position:relative;overflow:hidden";
        box.replaceChildren();
        let view: ReturnType<typeof book.renderTo>;
        let layer: HTMLDivElement | undefined;
        let ticket = 0;
        const paint = (r = view) => {
          const css = getComputedStyle(document.body);
          r?.themes.override("color", css.color, true);
          r?.themes.override("background", css.backgroundColor, true);
        };
        const themes = new MutationObserver(() => paint());
        themes.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
        cleanup = () => { themes.disconnect(); book.destroy(); box.replaceChildren(); };
        await book.ready;
        const chapters = (book.spine as unknown as { length: number }).length;
        let here = saved?.locator;
        let cfi = "", chapter = "";
        const show = () => {
          const total = book.locations.length();
          if (total && cfi) {
            pages = total;
            pageNo = Number(book.locations.locationFromCfi(cfi)) + 1;
          }
          chapterText = chapter;
          status = total && cfi ? `Page ${pageNo} of ${total}` : "";
        };
        const mount = async (m: "two" | "wide" | "scroll") => {
          const mine = ++ticket;
          const next = document.createElement("div");
          next.style.cssText = `position:absolute;top:0;bottom:0;left:0;right:0;margin:0 auto;max-width:${m === "two" ? 1400 : 960}px;padding:24px 0;box-sizing:border-box;background:var(--bg);opacity:0;transition:opacity .2s`;
          box.append(next);
          const r = book.renderTo(next, { width: "100%", height: "100%", spread: m === "two" ? "auto" : "none", ...(m === "scroll" ? { manager: "continuous", flow: "scrolled" } : {}) });
          r.on("relocated", (at: { start: { cfi: string; index: number } }) => {
            if (view && r !== view) return;
            here = cfi = at.start.cfi;
            chapter = `Chapter ${at.start.index + 1} of ${chapters}`;
            show();
            save(cfi, at.start.index / chapters);
            if (turned && (at as any).atEnd) markFinished(id);
          });
          r.on("keydown", key);
          r.hooks.content.register((c: any) => c.addStylesheetRules({ "body *:not(#x):not(h1):not(h2):not(h3):not(sup):not(sub)": { "font-size": "1em !important" } }));
          await r.display(here).catch(() => r.display());
          paint(r);
          r.themes.fontSize(`${loadSize("fontSize", 130)}%`);
          await r.display(here);
          if (mine !== ticket || closed) { r.destroy(); next.remove(); return; }
          const old = view, oldLayer = layer;
          view = r;
          layer = next;
          next.style.opacity = "1";
          setTimeout(() => { old?.destroy(); oldLayer?.remove(); }, 250);
        };
        const pagesKey = `locations:${id}`;
        const cached = localStorage.getItem(pagesKey);
        if (cached) book.locations.load(cached as any);
        await mount(mode);
        switchLayout = mount;
        applySize = () => {
          view.themes.fontSize(`${size}%`);
          view.display(here);
        };
        seek = (v) => view.display(book.locations.cfiFromLocation(v - 1) as unknown as string);
        turn = { prev: () => { turned = false; view.prev(); }, next: () => { turned = true; view.next(); } };
        if (!cached) book.locations.generate(1600).then(() => {
          if (closed) return;
          try { localStorage.setItem(pagesKey, book.locations.save() as unknown as string); } catch {}
          show();
        });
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
  let peak = 0;
  let low = Infinity;
  let dir = 0;
  let quiet: ReturnType<typeof setTimeout> | undefined;
  function wheel(e: WheelEvent) {
    if (isEpub && layout === "scroll") turned = true;
    active();
    if (!turn || !stage || e.ctrlKey || (isEpub && layout === "scroll")) return;
    clearTimeout(quiet);
    quiet = setTimeout(() => { moved = 0; used = false; }, 120);
    const delta = Math.abs(e.deltaY) > Math.abs(e.deltaX) ? e.deltaY : e.deltaX;
    const speed = Math.abs(delta);
    if (used) {
      // a new swipe: reversed, or speeding up again after slowing down
      const again = speed > 8 && (delta * dir < 0 || speed > low * 2 + 6);
      if (again && e.timeStamp - usedAt > 150) { used = false; moved = 0; }
      else if (speed < peak / 2) low = Math.min(low, speed);
      else if (low === Infinity) peak = Math.max(peak, speed);
    }
    const room = delta > 0 ? stage.scrollHeight - stage.clientHeight - stage.scrollTop : stage.scrollTop;
    if (!isEpub && room > 1) { moved = 0; return; }
    e.preventDefault();
    if (used) return;
    moved += delta;
    if (Math.abs(moved) < 40) return;
    used = true;
    usedAt = e.timeStamp;
    peak = speed;
    low = Infinity;
    dir = Math.sign(moved);
    if (moved > 0) turn.next();
    else turn.prev();
  }

  // iPad: swipe up or left for the next page, down or right for the previous one
  let from: { x: number; y: number; top: boolean; bottom: boolean } | null = null;
  function touchStart(e: TouchEvent) {
    active();
    const t = e.touches[0];
    from = e.touches.length === 1 && stage
      ? { x: t.clientX, y: t.clientY, top: stage.scrollTop <= 1, bottom: stage.scrollHeight - stage.clientHeight - stage.scrollTop <= 1 }
      : null;
  }
  function touchEnd(e: TouchEvent) {
    const start = from;
    from = null;
    if (!start || !turn || !stage) return;
    if (isEpub && layout === "scroll") { turned = true; return; }
    const dx = e.changedTouches[0].clientX - start.x;
    const dy = e.changedTouches[0].clientY - start.y;
    if (Math.max(Math.abs(dx), Math.abs(dy)) < 50) return;
    const sideways = Math.abs(dx) > Math.abs(dy);
    const forward = sideways ? dx < 0 : dy < 0;
    // a tall or zoomed PDF page scrolls first, and turns from its edge
    if (!isEpub && !sideways && !(forward ? start.bottom : start.top)) return;
    if (!isEpub && sideways && stage.scrollWidth > stage.clientWidth) return;
    if (forward) turn.next();
    else turn.prev();
  }

  function key(e: KeyboardEvent) {
    active();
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

<svelte:window onkeydown={key} onpointerdown={active} onpointermove={active} onwheel={active} />

<div class="reader">
  <header data-tauri-drag-region>
    <button class="back" onclick={onclose} title="Back" aria-label="Back"><svg viewBox="0 0 16 16"><path d="M10 3 5 8l5 5"/></svg></button>
    <span class="title" title={name}>{name}</span>
    <span class="chapter">{status}</span>
    <span class="status"></span>
    {#if turn}
      <Toolbar {layout} {setLayout} {changeSize} {size} epub={isEpub} />
    {/if}
  </header>
  <div class={["stage", isEpub && "epub"]} bind:this={stage} onwheel={wheel} ontouchstart={touchStart} ontouchend={touchEnd}></div>
  {#if turn}
    <button class="nav prev" onclick={() => turn?.prev()} aria-label="Previous page">&#8249;</button>
    <button class="nav next" onclick={() => turn?.next()} aria-label="Next page">&#8250;</button>
  {/if}
  <input class="scrub" type="range" min="1" max={pages || 1} value={drag ?? pageNo} disabled={!pages} aria-label="Go to page"
    oninput={(e) => scrub(Number(e.currentTarget.value))}
    onchange={(e) => { held = false; if (!busy) drag = null; e.currentTarget.blur(); }} />
</div>

<style>
  .reader { display: grid; grid-template-rows: auto 1fr; grid-template-columns: minmax(0, 1fr) auto; height: 100vh; }
  header { display: flex; align-items: center; gap: 12px; padding: 12px 16px 12px 84px; border-bottom: 1px solid var(--border); }
  header span { flex: 1; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  header .status { flex: none; max-width: 50%; }
  .stage { overflow: auto; min-height: 0; }
  /* gerakan trackpad di atas halaman EPUB diteruskan ke aplikasi, bukan ditelan iframe */
  .stage.epub :global(iframe) { pointer-events: none; }
  header .title { flex: 0 1 auto; min-width: 0; max-width: calc(50% - 210px); text-overflow: ellipsis; }
  header .status { margin-left: auto; }
  header button { flex: none; white-space: nowrap; }
  header .back { display: grid; place-items: center; width: 28px; height: 28px; padding: 0; border-radius: 50%; background: var(--border); }
  .back svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  header { position: relative; }
  header .chapter { position: absolute; left: 50%; transform: translateX(-50%); pointer-events: none; }
  header { grid-column: 1 / -1; }
  .scrub { -webkit-appearance: none; appearance: none; writing-mode: vertical-lr; direction: ltr; width: 14px; height: auto; margin: 16px 8px 16px 0; background: transparent; }
  .scrub::-webkit-slider-runnable-track { width: 3px; height: 100%; margin: 0 auto; border-radius: 2px; background: var(--border); }
  .scrub::-webkit-slider-thumb { -webkit-appearance: none; width: 11px; height: 11px; margin-left: -4px; border-radius: 50%; background: var(--muted); }
  .scrub:disabled { opacity: 0.4; }
  .stage :global(.epub-container)::-webkit-scrollbar { display: none; }

  .nav { display: none; position: fixed; top: 50%; transform: translateY(-50%); z-index: 20; width: 40px; height: 72px; align-items: center; justify-content: center; border: 0; background: none; color: inherit; opacity: .45; font-size: 36px; }
  .nav.prev { left: 0; }
  .nav.next { right: 0; }
  .nav:active { opacity: 1; }
  :global(html[data-mobile]) .nav { display: flex; }
  :global(html[data-mobile]) .stage { margin-left: 40px; margin-right: 40px; }
</style>
