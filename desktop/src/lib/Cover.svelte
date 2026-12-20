<script lang="ts">
  import Icon from "./Icon.svelte";
  import { cover, type Sample } from "./sample";

  let { book }: { book: Sample } = $props();
</script>

<div class="cover" style:background={cover(book.title)}>
  <div class="in">
    <span class="t">{book.title}</span>
    <span class="a">{book.author}</span>
  </div>
  {#if book.favorite}<span class="heart"><Icon name="heart" size={18} fill /></span>{/if}
</div>

<style>
  .cover { container-type: inline-size; position: relative; width: 100%; aspect-ratio: 2 / 3; border-radius: var(--radius); color: #fff; overflow: hidden; box-shadow: 0 6px 16px rgba(0, 0, 0, 0.35); }
  .in { height: 100%; padding: 9cqw; display: flex; flex-direction: column; justify-content: space-between; }
  .t { font-size: 11cqw; font-weight: 700; line-height: 1.2; }
  .a { font-size: 8.5cqw; opacity: 0.8; }
  .heart { position: absolute; top: 8px; right: 8px; }
</style>
