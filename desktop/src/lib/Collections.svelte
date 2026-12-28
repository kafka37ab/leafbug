<script lang="ts">
  import { contents, loadCollections } from "./contents.svelte";
  import { lib } from "./version.svelte";
  import { bookGestures } from "./bookGestures";
  import Page from "./Page.svelte";
  import { sample, cover } from "./sample";
  import { api } from "./api";
  import type { Collection } from "./types";

  let { title, onback, onopen }: { title: string; onback?: () => void; onopen: (key: number, name: string) => void } = $props();

  let mine = $state<Collection[]>([]);
  api.collectionsList().then((list) => (mine = list)).catch(console.error);
  loadCollections().catch(console.error);
  // hanya buku yang masih ada di library yang dihitung
  const count = (key: number) => {
    void lib.v;
    return (contents[key] ?? []).filter((id) => sample.some((b) => b.id === id)).length;
  };
  // sampul koleksi = buku pertama, urutannya sama dengan di layar detail
  const inside = (key: number) => {
    void lib.v;
    return sample.filter((b) => contents[key]?.includes(b.id));
  };
  const label = (n: number) => `${n} ${n === 1 ? "book" : "books"}`;
  const total = $derived(mine.reduce((n, c) => n + count(c.id), 0));

  // kunci pilihan: koleksi buatan pengguna = id, koleksi contoh = angka negatif
  let selected = $state<number[]>([]);
  const visible = $derived(mine.filter((c) => count(c.id) > 0));
  const shown = $derived(visible.toReversed().map((c) => c.id));
  let anchor = 0;
  let before: number[] = [];
  function toggle(key: number) {
    selected = selected.includes(key) ? selected.filter((x) => x !== key) : [...selected, key];
  }
  function beginDrag(key: number) {
    anchor = key;
    before = [...selected];
    if (!selected.includes(key)) selected = [...selected, key];
  }
  function dragTo(key: number) {
    const from = shown.indexOf(anchor);
    const to = shown.indexOf(key);
    if (from < 0 || to < 0) return;
    selected = [...new Set([...before, ...shown.slice(Math.min(from, to), Math.max(from, to) + 1)])];
  }
  // ada pilihan: klik memilih; tidak ada: buka detail koleksi
  function activate(key: number) {
    if (selected.length) return toggle(key);
    const name = mine.find((c) => c.id === key)?.name;
    onopen(key, name ?? "");
  }
  const onMobile = () => !!document.documentElement.dataset.mobile;
  const gestures = (key: number) => ({
    tap: () => activate(key),
    longPress: () => beginDrag(key),
    dragOver: dragTo,
  });
  function clearOutside(e: PointerEvent) {
    if (selected.length && e.button === 0 && !(e.target as Element).closest("[data-book], .delete-collection")) selected = [];
  }
  async function remove() {
    const keys = [...selected];
    selected = [];
    for (const key of keys) {
      try {
        await api.collectionDelete(key);
        mine = mine.filter((c) => c.id !== key);
      } catch (e) {
        console.error(e);
      }
    }
  }

  let editing = $state<number | null>(null);
  let cancelled = false;
  let error = $state("");
  function startRename(key: number) {
    if (selected.length) return toggle(key);
    cancelled = false;
    error = "";
    editing = key;
  }
  function selectText(el: HTMLInputElement) {
    el.focus();
    el.setSelectionRange(el.value.length, el.value.length);
  }
  async function finish(c: Collection, value: string) {
    editing = null;
    const name = value.trim();
    if (cancelled || !name || name === c.name) return;
    try {
      await api.collectionRename(c.id, name);
      c.name = name;
    } catch (e) {
      console.error(e);
      error = String(e).includes("UNIQUE") ? "That name is already used" : "Couldn't rename";
    }
  }

  let busy = false;
  async function create() {
    if (busy) return;
    busy = true;
    try {
      // drop abandoned empty collections (hidden from this page)
      const list = await api.collectionsList();
      for (const c of list) if (!c.book_ids.length) await api.collectionDelete(c.id);
      let name = "Untitled";
      for (let n = 2; list.some((c) => c.book_ids.length && c.name === name); n++) name = `Untitled ${n}`;
      const made = await api.collectionCreate(name, []);
      onopen(made.id, made.name);
    } catch (e) {
      console.error(e);
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && (selected = [])} onpointerdowncapture={clearOutside} />

<Page {title} {onback} count={`${total} ${total === 1 ? "book" : "books"}`}>
  {#snippet actions()}
    {#if error}<span class="error">{error}</span>{/if}
    {#if selected.length}
      <button class="delete-collection" onclick={remove}>Delete</button>
    {:else}
    <button class="new-collection" onclick={create}>New</button>
    {/if}
  {/snippet}
  {#if visible.length === 0}
    <p class="hint">No collections yet.</p>
  {/if}
  <div class="grid">
    {#each visible.toReversed() as c (c.id)}
      <div class={["card", selected.includes(c.id) && "sel"]}>
        <div data-book={c.id} use:bookGestures={gestures(c.id)}
          role="button" tabindex="0" aria-label={c.name} onclick={() => onMobile() && activate(c.id)}
          onkeydown={(e) => e.key === "Enter" && activate(c.id)}>
          {#if inside(c.id).length}
            <div class="cv collage" style="--n: {Math.round(Math.sqrt(inside(c.id).length))}">
              {#each inside(c.id) as b (b.id)}
                <span style={b.image ? `background-image: url("${b.image}")` : `background: ${cover(b.title)}`}></span>
              {/each}
            </div>
          {:else}
            <div class="cv blank"></div>
          {/if}
        </div>
        {#if editing === c.id}
          <input class="rename" value={c.name} use:selectText aria-label="Collection name"
            onblur={(e) => finish(c, e.currentTarget.value)}
            onkeydown={(e) => {
              e.stopPropagation();
              if (e.key === "Escape") cancelled = true;
              if (e.key === "Enter" || e.key === "Escape") e.currentTarget.blur();
            }} />
        {:else}
          <button class="name title" title="Rename" onclick={() => startRename(c.id)}>{c.name}</button>
        {/if}
        <div class="author">{label(count(c.id))}</div>
      </div>
    {/each}
  </div>
</Page>

<style>
  .collage { display: flex; flex-wrap: wrap; gap: 2px; aspect-ratio: 2 / 3; overflow: hidden; border-radius: var(--radius); background: #48484a; box-shadow: 0 6px 16px rgba(0, 0, 0, 0.35); }
  .collage span { flex: 1 1 calc(100% / var(--n) - 2px); min-width: 0; min-height: 0; background-size: cover; background-position: center; }
  .title { display: block; max-width: 100%; padding: 0; border: 0; background: none; color: inherit; font: inherit; font-weight: 600; text-align: left; cursor: text; }
  .rename { display: block; box-sizing: border-box; width: 100%; margin: 0; padding: 0; border: 0; border-radius: 6px; background: transparent; color: var(--text); font: inherit; font-weight: 600; }
  .error { color: #ff6b6b; font-size: 13px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 28px 24px; }
  .card { min-width: 0; }
  .cv { margin-bottom: 10px; }
  .name { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .author { color: var(--muted); font-size: 14px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .new-collection { padding: 6px 16px; border-radius: 999px; background: #0a84ff; color: #fff; font-size: 14px; font-weight: 600; }
  .blank { aspect-ratio: 2 / 3; border-radius: var(--radius); background: #48484a; box-shadow: 0 6px 16px rgba(0, 0, 0, 0.35); }
  .card:has(.blank) { align-self: end; }
  .card.sel .cv { outline: 3px solid #0a84ff; outline-offset: 4px; border-radius: var(--radius); }
  .delete-collection { padding: 6px 16px; border-radius: 999px; background: var(--surface); color: #ff6b6b; font-size: 14px; font-weight: 600; }
  .new-collection:disabled { opacity: 0.4; cursor: default; }
  /* red-delete */
  .delete-collection { background: #e5484d; color: #fff; }
  /* no-ring */
  .rename, .rename:focus, .rename:focus-visible { border-color: transparent; outline: none; box-shadow: none; }
  .rename { transform-origin: left center; animation: grow 0.15s ease-out forwards; }
  @keyframes grow { to { transform: scale(1.15); } }
</style>
