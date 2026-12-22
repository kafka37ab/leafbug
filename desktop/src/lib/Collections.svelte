<script lang="ts">
  import Page from "./Page.svelte";
  import Cover from "./Cover.svelte";
  import { sample } from "./sample";

  let { title, onback }: { title: string; onback?: () => void } = $props();

  // TODO: ganti dengan api.collectionsList(); sementara sampul placeholder
  const names = ["Weekend Reads", "For Research", "Indonesian Classics", "Travel Companions"];
  const collections = names.map((name, i) => ({
    id: i,
    books: i + 2,
    cover: { ...sample[i % sample.length], title: name, author: `${i + 2} books`, favorite: false },
  }));
  const total = collections.reduce((n, c) => n + c.books, 0);
</script>

<Page {title} {onback} count={`${total} ${total === 1 ? "book" : "books"}`}>
  {#snippet actions()}
    <button class="new-collection">New</button>
  {/snippet}
  <div class="grid">
    {#each collections as c (c.id)}
      <div class="card">
        <div class="cv"><Cover book={c.cover} /></div>
        <div class="name">{c.cover.title}</div>
        <div class="author">{c.cover.author}</div>
      </div>
    {/each}
  </div>
</Page>

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 28px 24px; }
  .card { min-width: 0; }
  .cv { margin-bottom: 10px; }
  .name { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .author { color: var(--muted); font-size: 14px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
