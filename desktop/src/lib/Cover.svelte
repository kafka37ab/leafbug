<script lang="ts">
  import Icon from "./Icon.svelte";
  import { cover, type Sample } from "./sample";
  import { isFav, toggleFav } from "./favorites.svelte";
  import { isWant, toggleWant } from "./want.svelte";
  import { isFinished } from "./finished";

  let { book, lovable = false }: { book: Sample; lovable?: boolean } = $props();
  const fav = $derived(isFav(book));

  // iPad: ikon hati dan bookmark baru muncul setelah cover ditekan lama
  const isNew = $derived(lovable && !book.readAt && !isFinished(book.id) && Date.now() / 1000 - (book.addedAt ?? 0) < 3 * 86400);
  const want = $derived(isWant(book));
  let revealed = $state(false);
  let broken = $state(false); // gambar sampul rusak: pakai sampul buatan
  $effect(() => {
    void book.image;
    broken = false;
  });

  function hold(node: HTMLElement) {
    if (!lovable) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let x0 = 0, y0 = 0, held = false;
    const dismiss = (e: PointerEvent) => {
      if (node.contains(e.target as Node)) return;
      revealed = false;
      window.removeEventListener("pointerdown", dismiss);
    };
    const down = (e: PointerEvent) => {
      if (e.pointerType !== "touch") return;
      held = false;
      x0 = e.clientX;
      y0 = e.clientY;
      clearTimeout(timer);
      timer = setTimeout(() => {
        held = true;
        revealed = !revealed;
        window.removeEventListener("pointerdown", dismiss);
        if (revealed) window.addEventListener("pointerdown", dismiss);
      }, 450);
    };
    const move = (e: PointerEvent) => {
      if (Math.hypot(e.clientX - x0, e.clientY - y0) > 10) clearTimeout(timer);
    };
    const stop = () => clearTimeout(timer);
    // setelah tekan lama, lepas jari tidak boleh membuka buku
    const click = (e: Event) => {
      if (!held) return;
      e.stopPropagation();
      e.preventDefault();
      held = false;
    };
    const menu = (e: Event) => e.preventDefault();
    // setelah tekan lama, cegah iOS mengirim klik/kilatan saat jari diangkat
    const end = (e: TouchEvent) => { if (held) e.preventDefault(); };
    node.addEventListener("pointerdown", down);
    node.addEventListener("pointermove", move);
    node.addEventListener("pointerup", stop);
    node.addEventListener("pointercancel", stop);
    node.addEventListener("click", click, true);
    node.addEventListener("contextmenu", menu);
    node.addEventListener("touchend", end, { passive: false });
    return {
      destroy() {
        clearTimeout(timer);
        window.removeEventListener("pointerdown", dismiss);
        node.removeEventListener("pointerdown", down);
        node.removeEventListener("pointermove", move);
        node.removeEventListener("pointerup", stop);
        node.removeEventListener("pointercancel", stop);
        node.removeEventListener("click", click, true);
        node.removeEventListener("contextmenu", menu);
        node.removeEventListener("touchend", end);
      },
    };
  }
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

{#snippet extras()}
  {#if lovable}
    <button class="heart love want" class:on={want} aria-pressed={want}
      aria-label={want ? "Remove from Want to Read" : "Add to Want to Read"}
      onclick={(e) => { e.stopPropagation(); toggleWant(book); }}>
      <Icon name="want" size={18} fill={want} />
    </button>
  {/if}
{/snippet}

<div class={["holder", lovable && "lib"]}>
{#if book.image && !broken}
  <div class="photo">
    <div class="art" class:revealed use:hold>
      <img src={book.image} alt={book.title} draggable="false" onerror={() => (broken = true)} />
      {@render heart()}
      {@render extras()}
    </div>
  </div>
{:else}
  <div class="cover art" class:revealed use:hold style:background={cover(book.title)}>
    <div class="in">
      <span class="t">{book.title}</span>
      <span class="a">{book.author}</span>
    </div>
    {@render heart()}
      {@render extras()}
  </div>
{/if}
  {#if isNew}<span class="new">New</span>{/if}
</div>

<style>
  .holder { display: contents; }
  .holder.lib { display: block; position: relative; }
  .photo { display: flex; align-items: flex-end; width: 100%; aspect-ratio: 2 / 3; min-height: 0; }
  .art { position: relative; width: 100%; }
  img { display: block; width: 100%; height: auto; border-radius: var(--radius); box-shadow: 0 6px 16px rgba(0, 0, 0, 0.35); }
  .cover { container-type: inline-size; aspect-ratio: 2 / 3; border-radius: var(--radius); color: #fff; overflow: hidden; box-shadow: 0 6px 16px rgba(0, 0, 0, 0.35); }
  .in { height: 100%; padding: 9cqw; display: flex; flex-direction: column; justify-content: space-between; }
  .t { font-size: 11cqw; font-weight: 700; line-height: 1.2; }
  .a { font-size: 8.5cqw; opacity: 0.8; }
  .heart { position: absolute; top: 8px; left: 8px; color: #fff; filter: drop-shadow(0 1px 3px rgba(0, 0, 0, 0.7)); }
  .love { display: grid; place-items: center; width: 32px; height: 32px; border-radius: 50%; background: rgba(0, 0, 0, 0.45); opacity: 0; transition: opacity 0.15s, transform 0.15s; }
  .art:hover .love, .love:focus-visible { opacity: 1; }
  .art { -webkit-touch-callout: none; -webkit-user-select: none; user-select: none; transition: transform 0.18s ease-out; }
  .art.revealed { transform: scale(1.06); z-index: 5; }
  .want { right: 8px; left: auto; }
  .new { position: absolute; left: 8px; bottom: 8px; z-index: 6; box-shadow: 0 2px 6px rgba(0, 0, 0, 0.5); padding: 3px 9px; border-radius: 999px; background: #0a84ff; color: #fff; font-size: 11px; font-weight: 800; letter-spacing: 0.05em; text-transform: uppercase; pointer-events: none; }
  :global(:root[data-mobile]) .love { opacity: 0 !important; pointer-events: none; }
  :global(:root[data-mobile]) .revealed .love { opacity: 1 !important; pointer-events: auto; transition: opacity 0.15s 0.12s, transform 0.15s; }
  :global(:root:not([data-mobile])) .art:not(:hover) span.heart { opacity: 0; }
</style>
