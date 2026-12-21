<script lang="ts">
  import "../dark.css";
  import "../app.css";
  import Sidebar from "$lib/Sidebar.svelte";
  import Library from "$lib/Library.svelte";
  import Home from "$lib/Home.svelte";
  import Import from "$lib/Import.svelte";
  import Soon from "$lib/Soon.svelte";
  import Share from "$lib/Share.svelte";
  import Collections from "$lib/Collections.svelte";
  import Reader from "$lib/Reader.svelte";
  import { syncImported } from "$lib/imported";

  const titles: Record<string, string> = {
    home: "Home",
    import: "Import",
    share: "Share",
    all: "All",
    want: "Want to Read",
    finished: "Finished",
    books: "Books",
    pdfs: "PDFs",
    loved: "Favorites",
    collections: "Collections",
    notes: "Notes",
    deleted: "Recently Deleted",
  };
  const soonViews = ["notes"];
  const libraryViews = ["all", "want", "finished", "books", "pdfs", "loved", "deleted"];

  $effect(() => {
    syncImported().catch(console.error);
  });

  let view = $state("home");
  let trail = $state<string[]>([]);
  let query = $state("");
  let openBookId = $state<number | null>(null);

  const title = $derived(titles[view] ?? view);
  const onback = $derived(view.startsWith("collection:") && trail.length ? back : undefined);

  function go(v: string) {
    if (v === view) return;
    trail.push(view);
    view = v;
  }
  function back() {
    const prev = trail.pop();
    if (prev) view = prev;
  }
  function search(q: string) {
    query = q;
    if (q && view !== "all") go("all");
  }
  function open(id: number) {
    openBookId = id;
  }
</script>

{#if openBookId !== null}
  <Reader bookId={openBookId} onclose={() => (openBookId = null)} />
{:else}
  <div class="app">
    <Sidebar {view} {query} onselect={go} onsearch={search} />
    <main>
      {#if libraryViews.includes(view) || view.startsWith("collection:")}
        <Library filter={view} {title} {query} {onback} onopen={open} />
      {:else if view === "home"}
        <Home {title} {onback} onopen={open} onnavigate={go} />
      {:else if view === "collections"}
        <Collections {title} {onback} />
      {:else if view === "share"}
        <Share />
      {:else if soonViews.includes(view)}
        <Soon {title} {onback} />
      {:else}
        <Import {title} {onback} />
      {/if}
    </main>
  </div>
{/if}

<style>
  main { min-width: 0; }
</style>
