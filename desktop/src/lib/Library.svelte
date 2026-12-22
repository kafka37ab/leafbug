<script lang="ts">
  import Page from "./Page.svelte";
  import Cover from "./Cover.svelte";
  import { isFav } from "./favorites.svelte";
  import { sample, type Sample } from "./sample";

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

  function match(b: Sample): boolean {
    switch (filter) {
      case "all":
      case "books":
      case "pdfs":
        return true;
      case "want": return b.status === "want";
      case "finished": return b.status === "finished";
      case "loved": return isFav(b);
      default: return false; // deleted, collection:* -> TODO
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
    const list = sample.filter((b) => match(b) && matchKind(b) && (!q || `${b.title} ${b.author}`.toLowerCase().includes(q)));
    if (sort === "title") return list.sort((a, b) => a.title.localeCompare(b.title));
    if (sort === "author") return list.sort((a, b) => (a.author ?? "").localeCompare(b.author ?? ""));
    return list.sort((a, b) => b.id - a.id);
  });
</script>

<Page {title} {onback} count={["all", "want", "finished", "loved"].includes(filter) ? `${books.length} ${books.length === 1 ? "book" : "books"}` : undefined} noScrollbar={filter === "all"}>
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
  </div>

  {#if books.length === 0}
    <p class="hint">No books here yet.</p>
  {:else}
    <div class="grid">
      {#each books as b (b.id)}
        <div class="card" role="button" tabindex="0" onclick={() => onopen(b.id)}
          onkeydown={(e) => e.key === "Enter" && e.target === e.currentTarget && onopen(b.id)}>
          <div class="cv"><Cover book={b} lovable /></div>
          <div class="name">{b.title}</div>
          <div class="author">{b.author}</div>
        </div>
      {/each}
    </div>
  {/if}
</Page>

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
</style>
