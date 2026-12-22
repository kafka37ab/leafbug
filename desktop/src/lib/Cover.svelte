<script lang="ts">
  import Icon from "./Icon.svelte";
  import { cover, type Sample } from "./sample";
  import { isFav, toggleFav } from "./favorites.svelte";

  let { book, lovable = false }: { book: Sample; lovable?: boolean } = $props();
  const fav = $derived(isFav(book));
</script>

{#snippet heart()}
  {#if lovable}
    <button class="heart love" class:on={fav} aria-pressed={fav}
      aria-label={fav ? "Remove from Favorites" : "Add to Favorites"}
      onclick={(e) => { e.stopPropagation(); toggleFav(book); }}>
      <Icon name="heart" size={18} fill={fav} />
    </button>
  {:else if fav}
    <span class="heart"><Icon name="heart" size={18} fill /></span>
  {/if}
{/snippet}

{#if book.image}
  <div class="photo">
    <div class="art">
      <img src={book.image} alt={book.title} draggable="false" />
      {@render heart()}
    </div>
  </div>
{:else}
  <div class="cover art" style:background={cover(book.title)}>
    <div class="in">
      <span class="t">{book.title}</span>
      <span class="a">{book.author}</span>
    </div>
    {@render heart()}
  </div>
{/if}

<style>
  .photo { display: flex; align-items: flex-end; width: 100%; aspect-ratio: 2 / 3; }
  .art { position: relative; width: 100%; }
  img { display: block; width: 100%; height: auto; border-radius: var(--radius); box-shadow: 0 6px 16px rgba(0, 0, 0, 0.35); }
  .cover { container-type: inline-size; aspect-ratio: 2 / 3; border-radius: var(--radius); color: #fff; overflow: hidden; box-shadow: 0 6px 16px rgba(0, 0, 0, 0.35); }
  .in { height: 100%; padding: 9cqw; display: flex; flex-direction: column; justify-content: space-between; }
  .t { font-size: 11cqw; font-weight: 700; line-height: 1.2; }
  .a { font-size: 8.5cqw; opacity: 0.8; }
  .heart { position: absolute; top: 8px; right: 8px; color: #fff; filter: drop-shadow(0 1px 3px rgba(0, 0, 0, 0.7)); }
  .love { display: grid; place-items: center; width: 32px; height: 32px; border-radius: 50%; background: rgba(0, 0, 0, 0.45); opacity: 0; transition: opacity 0.15s, transform 0.15s; }
  .art:hover .love, .love.on, .love:focus-visible { opacity: 1; }
  @media (hover: none) { .love { opacity: 1; } }
  .love:hover { transform: scale(1.12); }
</style>
