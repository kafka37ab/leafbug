<script lang="ts">
  import Page from "./Page.svelte";
  import Cover from "./Cover.svelte";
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

  function match(b: Sample): boolean {
    switch (filter) {
      case "all": return true;
      case "want": return b.status === "want";
      case "finished": return b.status === "finished";
      case "books": return b.format === "epub";
      case "pdfs": return b.format === "pdf";
      case "loved": return b.favorite;
      default: return false; // deleted, collection:* -> TODO
    }
  }

  const books = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const list = sample.filter((b) => match(b) && (!q || `${b.title} ${b.author}`.toLowerCase().includes(q)));
    if (sort === "title") return list.sort((a, b) => a.title.localeCompare(b.title));
    if (sort === "author") return list.sort((a, b) => (a.author ?? "").localeCompare(b.author ?? ""));
    return list.sort((a, b) => b.id - a.id);
  });
</script>

<Page {title} {onback}>
  {#snippet actions()}
    <div class="seg">
      {#each sorts as s}
        <button class={[sort === s.id && "on"]} onclick={() => (sort = s.id)}>{s.label}</button>
      {/each}
    </div>
  {/snippet}

  {#if books.length === 0}
    <p class="hint">No books here yet.</p>
  {:else}
    <div class="grid">
      {#each books as b (b.id)}
        <button class="card" onclick={() => onopen(b.id)}>
          <div class="cv"><Cover book={b} /></div>
          <div class="name">{b.title}</div>
          <div class="author">{b.author}</div>
        </button>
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

  .seg { display: flex; gap: 2px; padding: 3px; border-radius: 999px; background: var(--surface); }
  .seg button { padding: 5px 14px; border-radius: 999px; font-size: 14px; }
  .seg button.on { background: var(--seg-active); }
</style>
