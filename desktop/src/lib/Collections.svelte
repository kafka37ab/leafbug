<script module lang="ts">
  // koleksi contoh yang dihapus, berlaku sampai aplikasi ditutup
  let hidden = $state<number[]>([]);
</script>

<script lang="ts">
  import { contents, loadCollections } from "./contents.svelte";
  import { lib } from "./version.svelte";
  import { bookGestures } from "./bookGestures";
  import Page from "./Page.svelte";
  import Cover from "./Cover.svelte";
  import { sample } from "./sample";
  import { api } from "./api";
  import type { Collection } from "./types";

  let { title, onback, onopen }: { title: string; onback?: () => void; onopen: (key: number, name: string) => void } = $props();

  // empat koleksi contoh; koleksi buatan pengguna datang dari database
  const names = ["Weekend Reads", "For Research", "Indonesian Classics", "Travel Companions"];
  const collections = names.map((name, i) => ({
    id: i,
    books: i + 2,
    cover: { ...sample[i % sample.length], title: name, author: `${i + 2} books`, favorite: false },
  }));
  let mine = $state<Collection[]>([]);
  api.collectionsList().then((list) => (mine = list)).catch(console.error);
  loadCollections().catch(console.error);
  // hanya buku yang masih ada di library yang dihitung
  const count = (key: number) => {
    void lib.v;
    return (contents[key] ?? []).filter((id) => sample.some((b) => b.id === id)).length;
  };
  // sampul koleksi = buku pertama, urutannya sama dengan di layar detail
  const first = (key: number) => {
    void lib.v;
    return sample.find((b) => contents[key]?.includes(b.id));
  };
  const label = (n: number) => `${n} ${n === 1 ? "book" : "books"}`;
  const total = $derived(
    mine.reduce((n, c) => n + count(c.id), 0) +
      collections.filter((c) => !hidden.includes(c.id)).reduce((n, c) => n + count(-c.id - 1), 0),
  );

  // kunci pilihan: koleksi buatan pengguna = id, koleksi contoh = angka negatif
  let selected = $state<number[]>([]);
  const shown = $derived([...mine.toReversed().map((c) => c.id), ...collections.filter((c) => !hidden.includes(c.id)).map((c) => -c.id - 1)]);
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
    const name = key < 0 ? collections[-key - 1].cover.title : mine.find((c) => c.id === key)?.name;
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
      if (key < 0) {
        hidden.push(-key - 1);
        continue;
      }
      try {
        await api.collectionDelete(key);
        mine = mine.filter((c) => c.id !== key);
      } catch (e) {
        console.error(e);
      }
    }
  }

  // hanya boleh ada satu koleksi kosong
  const hasEmpty = $derived(mine.some((c) => count(c.id) === 0));

  let busy = false;
  async function create() {
    if (busy || hasEmpty) return;
    busy = true;
    try {
      let n = 1;
      while (mine.some((c) => c.name === `Untitled ${n}`)) n++;
      mine.push(await api.collectionCreate(`Untitled ${n}`, []));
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
    {#if selected.length}
      <button class="delete-collection" onclick={remove}>Delete</button>
    {:else}
    <button class="new-collection" onclick={create} disabled={hasEmpty}
      title={hasEmpty ? "Add a book to your empty collection first" : ""}>New</button>
    {/if}
  {/snippet}
  <div class="grid">
    {#each mine.toReversed() as c (c.id)}
      <div class={["card", selected.includes(c.id) && "sel"]} data-book={c.id} use:bookGestures={gestures(c.id)}
        role="button" tabindex="0" onclick={() => onMobile() && activate(c.id)}
        onkeydown={(e) => e.key === "Enter" && activate(c.id)}>
        {#if first(c.id)}
          <div class="cv"><Cover book={{ ...first(c.id)!, favorite: false }} /></div>
        {:else}
          <div class="cv blank"></div>
        {/if}
        <div class="name">{c.name}</div>
        <div class="author">{label(count(c.id))}</div>
      </div>
    {/each}
    {#each collections.filter((c) => !hidden.includes(c.id)) as c (c.id)}
      <div class={["card", selected.includes(-c.id - 1) && "sel"]} data-book={-c.id - 1} use:bookGestures={gestures(-c.id - 1)}
        role="button" tabindex="0" onclick={() => onMobile() && activate(-c.id - 1)}
        onkeydown={(e) => e.key === "Enter" && activate(-c.id - 1)}>
        <div class="cv"><Cover book={{ ...(first(-c.id - 1) ?? c.cover), favorite: false }} /></div>
        <div class="name">{c.cover.title}</div>
        <div class="author">{label(count(-c.id - 1))}</div>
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
  .new-collection { padding: 6px 16px; border-radius: 999px; background: #0a84ff; color: #fff; font-size: 14px; font-weight: 600; }
  .blank { aspect-ratio: 2 / 3; border-radius: var(--radius); background: #48484a; box-shadow: 0 6px 16px rgba(0, 0, 0, 0.35); }
  .card:has(.blank) { align-self: end; }
  .card.sel .cv { outline: 3px solid #0a84ff; outline-offset: 4px; border-radius: var(--radius); }
  .delete-collection { padding: 6px 16px; border-radius: 999px; background: var(--surface); color: #ff6b6b; font-size: 14px; font-weight: 600; }
  .new-collection:disabled { opacity: 0.4; cursor: default; }
</style>
