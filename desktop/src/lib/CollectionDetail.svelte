<script lang="ts">
  import Page from "./Page.svelte";
  import Cover from "./Cover.svelte";
  import Library from "./Library.svelte";
  import { bookGestures } from "./bookGestures";
  import { sample } from "./sample";
  import { lib } from "./version.svelte";
  import { loadCollections, addToCollection, removeFromCollection, contents } from "./contents.svelte";

  let { id, title, onback, onopen }: {
    id: number; title: string; onback?: () => void; onopen: (book: number) => void;
  } = $props();

  let picking = $state(false);
  loadCollections().catch(console.error);

  const books = $derived.by(() => {
    void lib.v;
    const ids = contents[id] ?? [];
    return sample.filter((b) => ids.includes(b.id));
  });

  // Mac: hold (or hold and drag) to select, then Remove Books. The books stay in the library.
  let selected = $state<number[]>([]);
  let anchor = 0;
  let before: number[] = [];
  const onMobile = () => !!document.documentElement.dataset.mobile;
  function toggle(book: number) {
    selected = selected.includes(book) ? selected.filter((x) => x !== book) : [...selected, book];
  }
  function activate(book: number) {
    if (selected.length) toggle(book);
    else onopen(book);
  }
  function beginDrag(book: number) {
    anchor = book;
    before = [...selected];
    if (!selected.includes(book)) selected = [...selected, book];
  }
  function dragTo(book: number) {
    const ids = books.map((b) => b.id);
    const from = ids.indexOf(anchor);
    const to = ids.indexOf(book);
    if (from < 0 || to < 0) return;
    selected = [...new Set([...before, ...ids.slice(Math.min(from, to), Math.max(from, to) + 1)])];
  }
  function clearOutside(e: PointerEvent) {
    if (selected.length && e.button === 0 && !(e.target as Element).closest("[data-book], .remove-books")) selected = [];
  }
  async function remove() {
    const ids = [...selected];
    selected = [];
    try {
      await removeFromCollection(id, ids);
    } catch (e) {
      console.error(e);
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

<svelte:window onkeydown={(e) => e.key === "Escape" && (selected = [])} onpointerdowncapture={clearOutside} />

{#if picking}
  <Library filter="all" title="All" query="" onback={() => (picking = false)} {onopen}
    pick={{ added: contents[id] ?? [], onadd: add }} />
{:else}
  <Page {title} {onback} count={`${books.length} ${books.length === 1 ? "book" : "books"}`}>
    {#snippet actions()}
      {#if selected.length}
        <button class="remove-books" onclick={remove}>Remove Books</button>
      {:else}
        <button class="add-books" onclick={() => (picking = true)}>Add Books</button>
      {/if}
    {/snippet}
    {#if books.length === 0}
      <p class="hint">No books here yet.</p>
    {:else}
      <div class="grid">
        {#each books as b (b.id)}
          <div class={["card", selected.includes(b.id) && "sel"]}>
            <div class="hit" role="button" tabindex="0" data-book={b.id}
              use:bookGestures={{ tap: () => activate(b.id), longPress: () => beginDrag(b.id), dragOver: dragTo }}
              onclick={() => onMobile() && activate(b.id)}
              onkeydown={(e) => e.key === "Enter" && e.target === e.currentTarget && activate(b.id)}>
              <div class="cv"><Cover book={b} lovable /></div>
              <div class="name">{b.title}</div>
              <div class="author">{b.author}</div>
            </div>
          </div>
        {/each}
      </div>
    {/if}
  </Page>
{/if}

<style>
  .add-books { padding: 6px 16px; border-radius: 999px; background: #0a84ff; color: #fff; font-size: 14px; font-weight: 600; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 28px 24px; }
  .card { display: block; text-align: left; min-width: 0; }
  .cv { margin-bottom: 10px; }
  .name { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .author { color: var(--muted); font-size: 14px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .remove-books { padding: 6px 16px; border-radius: 999px; background: #e5484d; color: #fff; font-size: 14px; font-weight: 600; }
  .card.sel .cv { outline: 3px solid #0a84ff; outline-offset: 4px; border-radius: var(--radius); }
  :global(:root[data-mobile]) .hit:focus { outline: none; }
</style>
