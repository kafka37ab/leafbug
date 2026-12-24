<script lang="ts">
  import Page from "./Page.svelte";
  import Cover from "./Cover.svelte";
  import { isFav, toggleFav } from "./favorites.svelte";
  import { bookGestures } from "./bookGestures";
  import { sample, type Sample } from "./sample";
  import { api } from "./api";
  import { coverFor } from "./covers";
  import { IMPORTED, syncImported } from "./imported";
  import { lib } from "./version.svelte";

  let { filter, title, query = "", onback, onopen }: {
    filter: string;
    title: string;
    query?: string;
    onback?: () => void;
    onopen: (id: number) => void;
  } = $props();

  type Sort = "recent" | "title" | "author";
  const sorts: { id: Sort; label: string }[] = [
    { id: "recent", label: "Recent" },
    { id: "title", label: "Title" },
    { id: "author", label: "Author" },
  ];
  let sort = $state<Sort>("recent");

  type Kind = "all" | "book" | "pdf";
  const kinds: { id: Kind; label: string }[] = [
    { id: "all", label: "All" },
    { id: "book", label: "Books" },
    { id: "pdf", label: "PDFs" },
  ];
  const initialKind = (f: string): Kind => (f === "books" ? "book" : f === "pdfs" ? "pdf" : "all");
  let picked = $state<Kind | null>(null);
  const kind = $derived(picked ?? initialKind(filter));
  $effect(() => {
    void filter;
    picked = null;
  });

  // Recently Deleted: buku yang dihapus lunak, bisa dikembalikan atau dihapus permanen
  let deleted = $state<Sample[]>([]);
  async function loadDeleted() {
    const rows = await api.getDeleted();
    deleted = await Promise.all(
      rows.map(async (b) => ({
        id: IMPORTED + b.id, title: b.title, author: b.author ?? "", format: b.format,
        favorite: b.favorite, status: "none", percent: 0, image: await coverFor(b.hash, b.path),
      }) as Sample),
    );
  }
  $effect(() => {
    if (filter === "deleted") loadDeleted().catch(console.error);
  });

  // klik kanan di Mac: Delete / Restore / Delete Permanently
  let menu = $state<{ x: number; y: number; b: Sample } | null>(null);
  function onctx(e: MouseEvent, b: Sample) {
    if (document.documentElement.dataset.mobile || b.id < IMPORTED) return; // iPad dan buku contoh
    e.preventDefault();
    menu = { x: Math.min(e.clientX, window.innerWidth - 200), y: Math.min(e.clientY, window.innerHeight - 100), b };
  }
  async function run(action: "delete" | "restore" | "purge") {
    const b = menu!.b;
    menu = null;
    const id = b.id - IMPORTED;
    try {
      if (action === "delete") {
        await api.deleteBook(id);
        const i = sample.findIndex((s) => s.id === b.id);
        if (i >= 0) sample.splice(i, 1);
        lib.v++;
      } else if (action === "restore") {
        await api.recoverBook(id);
        await syncImported();
        await loadDeleted();
      } else {
        await api.purgeBook(id);
        await loadDeleted();
      }
    } catch (e) {
      console.error(e);
    }
  }

  let selected = $state<number[]>([]);
  $effect(() => {
    void filter;
    selected = [];
  });
  const onMobile = () => !!document.documentElement.dataset.mobile;
  function toggleSelect(id: number) {
    selected = selected.includes(id) ? selected.filter((x) => x !== id) : [...selected, id];
  }
  function activate(id: number) {
    if (filter === "deleted") return;
    if (selected.length) toggleSelect(id);
    else onopen(id);
  }
  let anchor = 0;
  let before: number[] = [];
  function beginDrag(id: number) {
    anchor = id;
    before = [...selected];
    if (!selected.includes(id)) selected = [...selected, id];
  }
  function dragTo(id: number) {
    const ids = books.map((b) => b.id);
    const from = ids.indexOf(anchor);
    const to = ids.indexOf(id);
    if (from < 0 || to < 0) return;
    const range = ids.slice(Math.min(from, to), Math.max(from, to) + 1);
    const next = [...new Set([...before, ...range])];
    if (next.join() !== selected.join()) selected = next;
  }
  function clearOutside(e: PointerEvent) {
    if (!selected.length || e.button !== 0) return;
    if (!(e.target as Element).closest("[data-book], div.bar, .ctx, .del")) selected = [];
  }
  async function deleteSelected() {
    const ids = [...selected];
    selected = [];
    for (const id of ids) {
      try {
        if (id >= IMPORTED) await api.purgeBook(id - IMPORTED);
        const i = sample.findIndex((x) => x.id === id);
        if (i >= 0) sample.splice(i, 1);
      } catch (e) {
        console.error(e);
      }
    }
    lib.v++;
  }

  function match(b: Sample): boolean {
    switch (filter) {
      case "all":
      case "books":
      case "pdfs":
        return true;
      case "want": return b.status === "want";
      case "finished": return b.status === "finished";
      case "loved": return isFav(b);
      case "deleted": return true;
      default: return false; // collection:* -> TODO
    }
  }

  function matchKind(b: Sample): boolean {
    switch (kind) {
      case "book": return b.format === "epub";
      case "pdf": return b.format === "pdf";
      default: return true;
    }
  }

  const books = $derived.by(() => {
    const q = query.trim().toLowerCase();
    void lib.v;
    const list = (filter === "deleted" ? deleted : sample).filter((b) => match(b) && matchKind(b) && (!q || `${b.title} ${b.author}`.toLowerCase().includes(q)));
    if (sort === "title") return list.sort((a, b) => a.title.localeCompare(b.title));
    if (sort === "author") return list.sort((a, b) => (a.author ?? "").localeCompare(b.author ?? ""));
    return list.sort((a, b) => b.id - a.id);
  });
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && (selected = [])} onpointerdowncapture={clearOutside} />

<Page {title} {onback} count={["all", "want", "finished", "loved", "deleted"].includes(filter) ? `${books.length} ${books.length === 1 ? "book" : "books"}` : undefined} noScrollbar={filter === "all"}>
  {#snippet actions()}
    <div class="seg">
      {#each sorts as s}
        <button class={[sort === s.id && "on"]} onclick={() => (sort = s.id)}>{s.label}</button>
      {/each}
    </div>
  {/snippet}

  <div class="chips">
    {#each kinds as k}
      <button class={["chip", kind === k.id && "on"]} onclick={() => (picked = k.id)}>{k.label}</button>
    {/each}
    {#if selected.length}
      <button class="chip del" onclick={deleteSelected}>Delete</button>
    {/if}
  </div>

  {#if books.length === 0}
    <p class="hint">No books here yet.</p>
  {:else}
    <div class="grid">
      {#each books as b (b.id)}
        <div class={["card", selected.includes(b.id) && "sel"]} role="button" tabindex="0"
          onclick={() => onMobile() && activate(b.id)}
          data-book={b.id}
          use:bookGestures={{
            instant: selected.length > 0,
            tap: () => activate(b.id),
            doubleTap: () => filter !== "deleted" && toggleFav(b),
            longPress: () => !onMobile() && filter !== "deleted" && beginDrag(b.id),
            dragOver: (id) => filter !== "deleted" && dragTo(id),
          }}
          oncontextmenu={(e) => onctx(e, b)}
          onkeydown={(e) => e.key === "Enter" && e.target === e.currentTarget && activate(b.id)}>
          <div class="cv"><Cover book={b} lovable /></div>
          <div class="name">{b.title}</div>
          <div class="author">{b.author}</div>
        </div>
      {/each}
    </div>
  {/if}
</Page>

{#if selected.length}
  <div class="bar">
    <span>{selected.length} selected</span>
    <button onclick={() => (selected = [])}>Cancel</button>
    <button class="danger" onclick={deleteSelected}>Delete</button>
  </div>
{/if}

{#if menu}
  <button class="scrim" aria-label="Close menu" onclick={() => (menu = null)}
    oncontextmenu={(e) => { e.preventDefault(); menu = null; }}></button>
  <div class="ctx" style:left="{menu.x}px" style:top="{menu.y}px">
    {#if filter === "deleted"}
      <button onclick={() => run("restore")}>Restore</button>
      <button class="danger" onclick={() => run("purge")}>Delete Permanently</button>
    {:else}
      <button class="danger" onclick={() => run("delete")}>Delete</button>
    {/if}
  </div>
{/if}

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 28px 24px; }
  .card { display: block; text-align: left; min-width: 0; }
  .cv { margin-bottom: 10px; }
  .name { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .author { color: var(--muted); font-size: 14px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .chips { display: flex; gap: 8px; margin: 0 0 24px; }
  .chip { padding: 6px 16px; border-radius: 999px; background: var(--surface); color: var(--muted); font-size: 14px; font-weight: 500; }
  .chip.on { background: var(--seg-active); color: var(--text); }
  .seg { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 2px; padding: 3px; border-radius: 999px; background: var(--surface); }
  .seg button { padding: 5px 16px; border-radius: 999px; font-size: 14px; line-height: 20px; text-align: center; }
  .seg button.on { background: var(--seg-active); }

  .card.sel .cv { outline: 3px solid #0a84ff; outline-offset: 4px; border-radius: var(--radius); }
  .bar { position: fixed; left: 50%; bottom: 24px; transform: translateX(-50%); z-index: 40; display: flex; align-items: center; gap: 16px; padding: 10px 20px; border-radius: 999px; background: var(--selected); box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5); white-space: nowrap; }
  .bar .danger { color: #ff6b6b; font-weight: 600; }

  .chip.del { margin-left: auto; color: #ff6b6b; font-weight: 600; }

  .seg, .chips { -webkit-user-select: none; user-select: none; }

  .scrim { position: fixed; inset: 0; z-index: 50; background: transparent; }
  .ctx { position: fixed; z-index: 51; min-width: 180px; padding: 6px; border-radius: 10px; background: var(--selected); box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5); }
  .ctx button { display: block; width: 100%; padding: 8px 12px; border-radius: 6px; font-size: 14px; text-align: left; }
  .ctx button:hover { background: var(--seg-active); }
  .ctx .danger { color: #ff6b6b; }
</style>
