<script lang="ts">
  import Page from "./Page.svelte";
  import Cover from "./Cover.svelte";
  import Library from "./Library.svelte";
  import { sample } from "./sample";
  import { api } from "./api";
  import { lib } from "./version.svelte";
  import { loadCollections, addToCollection, contents } from "./contents.svelte";

  let { id, title, onback, onopen, onrename }: {
    id: number; title: string; onback?: () => void; onopen: (book: number) => void;
    onrename: (name: string) => void;
  } = $props();

  let picking = $state(false);
  loadCollections().catch(console.error);

  const books = $derived.by(() => {
    void lib.v;
    const ids = contents[id] ?? [];
    return sample.filter((b) => ids.includes(b.id));
  });

  let error = $state("");
  async function rename(name: string) {
    error = "";
    try {
      await api.collectionRename(id, name);
      onrename(name);
    } catch (e) {
      console.error(e);
      error = String(e).includes("UNIQUE") ? "That name is already used" : "Couldn't rename";
    }
  }

  async function add(ids: number[]) {
    try {
      await addToCollection(id, ids);
      picking = false;
    } catch (e) {
      console.error(e);
    }
  }
</script>

{#if picking}
  <Library filter="all" title="All" query="" onback={() => (picking = false)} {onopen}
    pick={{ added: contents[id] ?? [], onadd: add }} />
{:else}
  <Page {title} {onback} onrename={id > 0 ? rename : undefined} count={`${books.length} ${books.length === 1 ? "book" : "books"}`}>
    {#snippet actions()}
      {#if error}<span class="error">{error}</span>{/if}
      <button class="add-books" onclick={() => (picking = true)}>Add Books</button>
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
{/if}

<style>
  .error { color: #ff6b6b; font-size: 13px; }
  .add-books { padding: 6px 16px; border-radius: 999px; background: #0a84ff; color: #fff; font-size: 14px; font-weight: 600; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 28px 24px; }
  .card { display: block; text-align: left; min-width: 0; }
  .cv { margin-bottom: 10px; }
  .name { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .author { color: var(--muted); font-size: 14px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
