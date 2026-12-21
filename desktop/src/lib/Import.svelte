<script module lang="ts">
  import { api } from "./api";
  import { syncImported } from "./imported";
  import type { Sample } from "./sample";

  // Disimpan di level modul: tetap ada saat pindah menu.
  const job = $state({ done: 0, total: 0, skipped: 0, failed: 0, added: [] as Sample[] });
  let queue = Promise.resolve();

  function add(paths: string[]) {
    if (job.done === job.total) Object.assign(job, { done: 0, total: 0, skipped: 0, failed: 0 });
    job.total += paths.length;
    for (const path of paths) {
      queue = queue.then(async () => {
        try {
          const r = await api.importBooks([path]);
          job.skipped += r.skipped_duplicates;
          job.failed += r.failed.length;
          if (r.added) job.added.unshift(...(await syncImported()));
        } catch (e) {
          console.error(e);
          job.failed += 1;
        }
        job.done += 1;
      });
    }
  }
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import Page from "./Page.svelte";
  import Cover from "./Cover.svelte";
  let { title, onback }: { title: string; onback?: () => void } = $props();

  let dragging = $state(false);

  // mulai dari layar kosong lagi, kecuali unggahan masih berjalan
  onMount(() => {
    if (job.done === job.total) {
      Object.assign(job, { done: 0, total: 0, skipped: 0, failed: 0, added: [] });
    }
  });
  const busy = $derived(job.done < job.total);
  const summary = $derived.by(() => {
    if (!job.total) return "Drag EPUB or PDF files from Finder.";
    if (busy) return `Adding ${job.done + 1} of ${job.total}…`;
    const parts = [`Added ${job.total - job.skipped - job.failed} of ${job.total}`];
    if (job.skipped) parts.push(`${job.skipped} already in your library`);
    if (job.failed) parts.push(`${job.failed} couldn't be added`);
    return parts.join(", ") + ".";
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

<Page {title} {onback}
  count={job.added.length ? `${job.added.length} ${job.added.length === 1 ? "book" : "books"}` : ""}>
  <div class="drop" class:dragging class:filled={job.added.length > 0}>
    {#if !job.added.length}
      <h2>{dragging ? "Release to Add" : "Drop Books Here"}</h2>
    {/if}
    {#if !job.added.length || busy || job.skipped || job.failed}
      <p>{summary}</p>
    {/if}
    {#if busy}
      <div class="bar" role="progressbar" aria-valuemin="0" aria-valuemax={job.total} aria-valuenow={job.done}>
        <div style:width="{Math.max(5, (job.done / job.total) * 100)}%"></div>
      </div>
    {/if}

    {#if job.added.length}
    <div class="grid">
      {#each job.added as b (b.id)}
        <div class="item">
          <Cover book={b} />
          <div class="name">{b.title}</div>
        </div>
      {/each}
    </div>
  {/if}
  </div>
</Page>

<style>
  .drop {
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    min-height: calc(100vh - 160px); margin-bottom: -40px; padding: 32px; border-radius: 20px;
    background: rgba(128, 128, 128, 0.07);
    box-shadow: inset 0 0 0 1px rgba(128, 128, 128, 0.14);
  }
  .drop.dragging { background: rgba(10, 132, 255, 0.1); box-shadow: inset 0 0 0 2px #0a84ff; }
  h2 { margin: 0 0 6px; font-size: 22px; font-weight: 600; }
  p { margin: 0; font-size: 13px; color: #8e8e93; }
  .bar { width: min(320px, 70%); height: 6px; margin-top: 16px; border-radius: 6px; background: rgba(128, 128, 128, 0.25); overflow: hidden; }
  .bar div { height: 100%; background: #0a84ff; transition: width 0.25s; }
  .drop.filled { justify-content: flex-start; align-items: stretch; }
  .filled p, .filled .bar { align-self: center; margin: 0 0 20px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); align-items: end; gap: 28px 24px; }
  .item { min-width: 0; }
  .name { margin-top: 10px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
