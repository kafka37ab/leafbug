<script module lang="ts">
  import { api } from "./api";
  import { syncImported } from "./imported";
  import type { Sample } from "./sample";

  type Slot = { key: number; name: string; book?: Sample };

  // Disimpan di level modul: unggahan tetap jalan saat pindah menu.
  const job = $state({ done: 0, total: 0, skipped: 0, failed: 0, slots: [] as Slot[] });
  let queue = Promise.resolve();
  let nextKey = 0;

  function add(paths: string[]) {
    if (job.done === job.total) Object.assign(job, { done: 0, total: 0, skipped: 0, failed: 0 });
    job.total += paths.length;

    const incoming = paths.map((path) => ({
      path,
      key: nextKey++,
      name: (path.split("/").pop() ?? path).replace(/\.(epub|pdf)$/i, ""),
    }));
    // urutan sama dengan Library: yang terbaru di kiri atas
    job.slots.unshift(...incoming.map(({ key, name }) => ({ key, name })).reverse());

    for (const { path, key } of incoming) {
      queue = queue.then(async () => {
        let book: Sample | undefined;
        try {
          const r = await api.importBooks([path]);
          job.skipped += r.skipped_duplicates;
          job.failed += r.failed.length;
          if (r.added) book = (await syncImported()).at(-1);
        } catch (e) {
          console.error(e);
          job.failed += 1;
        }
        const slot = job.slots.find((s) => s.key === key);
        if (slot && book) slot.book = book;
        else job.slots = job.slots.filter((s) => s.key !== key);
        job.done += 1;
      });
    }
  }
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import Page from "./Page.svelte";
  import Cover from "./Cover.svelte";
  import { cover } from "./sample";
  let { title, onback, ondone }: { title: string; onback?: () => void; ondone?: () => void } = $props();

  let dragging = $state(false);

  const mobile = !!document.documentElement.dataset.mobile;
  async function choose() {
    try {
      const picked = await open({ multiple: true, filters: [{ name: "Books", extensions: ["epub", "pdf"] }] });
      if (!picked) return;
      // iPad returns file:// addresses; the importer needs plain paths
      add(picked.map((p) => (p.startsWith("file://") ? decodeURIComponent(new URL(p).pathname) : p)));
    } catch (e) {
      console.error(e);
    }
  }

  // mulai dari layar kosong lagi, kecuali unggahan masih berjalan
  onMount(() => {
    if (job.done === job.total) {
      Object.assign(job, { done: 0, total: 0, skipped: 0, failed: 0, slots: [] });
    }
  });

  // like the companion app: show the result briefly, then open the library
  $effect(() => {
    if (!job.total || job.done < job.total || job.failed || dragging) return;
    const timer = setTimeout(() => ondone?.(), 1600);
    return () => clearTimeout(timer);
  });

  const status = $derived.by(() => {
    if (job.done < job.total) return `Adding ${job.done + 1} of ${job.total}…`;
    const n = job.slots.length;
    const parts = n ? [`${n} ${n === 1 ? "book" : "books"}`] : [];
    if (job.skipped) parts.push(`${job.skipped} already in your library`);
    if (job.failed) parts.push(`${job.failed} couldn't be added`);
    return parts.join(", ");
  });

  $effect(() => {
    const unlisten = getCurrentWebview().onDragDropEvent(({ payload }) => {
      if (payload.type === "enter") dragging = true;
      else if (payload.type === "leave") dragging = false;
      else if (payload.type === "drop") {
        dragging = false;
        add(payload.paths);
      }
    });
    return () => { unlisten.then((stop) => stop()); };
  });
</script>

<Page {title} {onback} count={status}>
  {#if mobile && job.slots.length === 0}
    <div class="wrap">
      <div class="center">
        <h2><span>Bring your own books</span>in from Files</h2>
        <p>EPUB or PDF</p>
        <button class="choose" onclick={choose}>Choose Files</button>
      </div>
      <div class="status"><span aria-hidden="true">△</span> {status || "Ready to import"}</div>
    </div>
  {:else}
  <div class="drop" class:dragging class:filled={job.slots.length > 0}>
    {#if job.slots.length === 0}
      <h2>{dragging ? "Release to Add" : "Drop Books Here"}</h2>
      <p>Drag EPUB or PDF files from Finder.</p>
    {:else}
      <div class="grid">
        {#each job.slots as slot (slot.key)}
          <div class="item">
            {#if slot.book}
              <div class="sharpen"><Cover book={slot.book} /></div>
            {:else}
              <div class="waiting" role="img" aria-label="Adding {slot.name}" style:--art={cover(slot.name)}></div>
            {/if}
            <div class="name">{slot.book?.title ?? slot.name}</div>
          </div>
        {/each}
      </div>
    {/if}
  </div>
  {/if}
</Page>

<style>
  .drop {
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    min-height: calc(100vh - 160px); margin-bottom: -40px; padding: 32px; border-radius: 20px;
    background: rgba(128, 128, 128, 0.07);
    box-shadow: inset 0 0 0 1px rgba(128, 128, 128, 0.14);
  }
  .drop.filled { justify-content: flex-start; align-items: stretch; }
  .drop.dragging { background: rgba(10, 132, 255, 0.1); box-shadow: inset 0 0 0 2px #0a84ff; }
  h2 { margin: 0 0 6px; font-size: 22px; font-weight: 600; }
  p { margin: 0; font-size: 13px; color: #8e8e93; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); align-items: end; gap: 28px 24px; }
  .item { min-width: 0; }
  .name { margin-top: 10px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .waiting { position: relative; overflow: hidden; aspect-ratio: 2 / 3; border-radius: var(--radius); }
  .waiting::before {
    content: ""; position: absolute; inset: -24px; filter: blur(18px);
    background:
      radial-gradient(circle at 30% 25%, rgba(255, 255, 255, 0.45), transparent 30%),
      radial-gradient(circle at 70% 70%, rgba(0, 0, 0, 0.45), transparent 35%),
      var(--art);
    animation: breathe 1.8s ease-in-out infinite alternate;
  }
  @keyframes breathe { from { opacity: 0.45; } to { opacity: 0.8; } }
  .sharpen { animation: sharpen 1.6s ease-out backwards; }
  @keyframes sharpen {
    from { filter: blur(20px); opacity: 0.6; clip-path: inset(0 round 10px); }
    to { filter: blur(0); opacity: 1; clip-path: inset(0 round 10px); }
  }
  @media (prefers-reduced-motion: reduce) { .waiting::before, .sharpen { animation: none; } }
  .wrap { min-height: calc(100vh - 150px); display: flex; flex-direction: column; }
  .center { width: 100%; max-width: 520px; margin: auto; padding: 8px 0 24px; display: flex; flex-direction: column; align-items: center; }
  .center h2 { margin: 0 0 12px; font-size: 26px; font-weight: 700; line-height: 1.2; text-align: center; letter-spacing: -0.01em; }
  .center h2 span { display: block; color: var(--muted); }
  .center p { margin-top: 14px; font-size: 14px; line-height: 1.4; }
  .choose { margin-top: 24px; height: 44px; padding: 0 28px; border-radius: 999px; background: #0a84ff; color: #fff; font-size: 16px; font-weight: 600; }
  .status { display: flex; gap: 14px; padding: 14px 20px; border-radius: 12px; background: var(--surface); color: var(--muted); font-size: 12px; letter-spacing: 0.2em; text-transform: uppercase; }
</style>
