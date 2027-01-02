<script lang="ts">
  import "../dark.css";
  import "../app.css";
  import Sidebar from "$lib/Sidebar.svelte";
  import Library from "$lib/Library.svelte";
  import Home from "$lib/Home.svelte";
  import Import from "$lib/Import.svelte";
  import Soon from "$lib/Soon.svelte";
  import Connect from "$lib/Connect.svelte";
  import Scan from "$lib/Scan.svelte";
  import { api } from "$lib/api";
  import Collections from "$lib/Collections.svelte";
  import CollectionDetail from "$lib/CollectionDetail.svelte";
  import Reader from "$lib/Reader.svelte";
  import { syncImported } from "$lib/imported";

  const titles: Record<string, string> = {
    home: "Home",
    import: "Import",
    connect: "Sync",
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

  let mobile = $state(false);
  api.isMobile().then((m) => {
    mobile = m;
    if (m) document.documentElement.dataset.mobile = "1";
  }).catch(console.error);

  let view = $state("home");
  let trail = $state<string[]>([]);
  let query = $state("");
  let openBookId = $state<number | null>(null);

  let collectionName = $state("");
  const title = $derived(view.startsWith("collection:") ? collectionName : (titles[view] ?? view));

  // iPad: Home dan Connect sudah diberi nama oleh tab di atas, judul besar tidak perlu
  $effect(() => {
    document.documentElement.toggleAttribute("data-notitle", mobile && (view === "home" || view === "connect" || view === "import"));
  });
  const onback = $derived(view.startsWith("collection:") && trail.length ? back : undefined);

  function go(v: string) {
    if (v === view) return;
    trail.push(view);
    view = v;
  }
  function openCollection(key: number, name: string) {
    collectionName = name;
    go(`collection:${key}`);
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

<!-- no right-click menu, except in text fields (copy and paste) -->
<svelte:window oncontextmenu={(e) => (e.target as Element).closest?.("input, textarea") || e.preventDefault()} />

{#if openBookId !== null}
  <Reader bookId={openBookId} onclose={() => (openBookId = null)} />
{:else}
  <div class="app">
    <Sidebar {view} {query} {mobile} onselect={go} onsearch={search} />
    <main>
      {#if libraryViews.includes(view)}
        <Library filter={view} {title} {query} {onback} onopen={open} />
      {:else if view === "home"}
        <Home {title} {onback} onopen={open} onnavigate={go} />
      {:else if view === "collections"}
        <Collections {title} {onback} onopen={openCollection} />
      {:else if view.startsWith("collection:")}
        {#key view}<CollectionDetail id={Number(view.slice("collection:".length))} {title} {onback} onopen={open} />{/key}
      {:else if view === "connect"}
        {#if mobile}<Scan {title} ondone={() => go("home")} />{:else}<Connect />{/if}
      {:else if soonViews.includes(view)}
        <Soon {title} {onback} />
      {:else}
        <Import {title} {onback} ondone={() => go("all")} />
      {/if}
    </main>
  </div>
{/if}

<style>
  main { min-width: 0; }
</style>
