<script lang="ts">
  import Icon from "./Icon.svelte";

  let { view, query, mobile, onselect, onsearch }: {
    mobile: boolean;
    view: string;
    query: string;
    onselect: (v: string) => void;
    onsearch: (q: string) => void;
  } = $props();

  type Item = { id: string; label: string; icon: string };

  const groups: { label: string; items: Item[] }[] = [
    {
      label: "Leafbug",
      items: [
        { id: "home", label: "Home", icon: "home" },
        { id: "import", label: "Import", icon: "download" },
        { id: "connect", label: "Sync", icon: "qrcode" },
      ],
    },
    {
      label: "Library",
      items: [
        { id: "all", label: "All", icon: "book" },
        { id: "want", label: "Want to Read", icon: "want" },
        { id: "finished", label: "Finished", icon: "finished" },
        { id: "loved", label: "Favorites", icon: "heart" },
        { id: "collections", label: "Collections", icon: "folder" },
      ],
    },
  ];

  const more: Item[] = [
    { id: "deleted", label: "Recently Deleted", icon: "trash" },
  ];

  // iPad: menu atas ala Apple Books, submenu Library di bawahnya
  const libraryItems = groups[1].items;
  const topItems: { id: string; label: string }[] = [
    { id: "home", label: "Home" },
    { id: "import", label: "Import" },
    { id: "connect", label: "Sync" },
    { id: "library", label: "Library" },
  ];
  const inLibrary = $derived(libraryItems.some((i) => i.id === view) || view.startsWith("collection:"));
  const activeSub = $derived(view.startsWith("collection:") ? "collections" : view);
  let lastLibrary = $state("all");
  $effect(() => {
    if (inLibrary) lastLibrary = view;
  });

  // iPad: geser kiri/kanan untuk pindah antar bagian Library
  $effect(() => {
    if (!mobile || !inLibrary) return;
    let x0 = 0, y0 = 0, ok = false;
    let timer: ReturnType<typeof setTimeout>;
    const start = (e: TouchEvent) => {
      const t = e.target as HTMLElement;
      ok = e.touches.length === 1 && !t.closest(".reader, input, select, textarea, [data-noswipe]");
      x0 = e.touches[0].clientX;
      y0 = e.touches[0].clientY;
    };
    const end = (e: TouchEvent) => {
      if (!ok) return;
      ok = false;
      const t = e.changedTouches[0];
      const dx = t.clientX - x0, dy = t.clientY - y0;
      if (Math.abs(dx) < 70 || Math.abs(dx) < Math.abs(dy) * 1.8) return;
      const i = libraryItems.findIndex((it) => it.id === view);
      const next = libraryItems[i + (dx < 0 ? 1 : -1)];
      if (i < 0 || !next) return;
      const root = document.documentElement;
      clearTimeout(timer);
      root.dataset.swipe = dx < 0 ? "next" : "prev";
      timer = setTimeout(() => delete root.dataset.swipe, 320);
      onselect(next.id);
    };
    window.addEventListener("touchstart", start, { passive: true });
    window.addEventListener("touchend", end, { passive: true });
    return () => {
      clearTimeout(timer);
      window.removeEventListener("touchstart", start);
      window.removeEventListener("touchend", end);
    };
  });

  // TODO: isi dari api.collectionsList(); id berbentuk "collection:<id>"
  const collections: Item[] = [];
</script>

{#if mobile}
  <nav class="topnav">
    <div class="top">
      <div class="capsule">
        {#each topItems as it}
          <button class={["seg", (it.id === "library" ? inLibrary : view === it.id) && "on"]}
            onclick={() => onselect(it.id === "library" ? lastLibrary : it.id)}>{it.label}</button>
        {/each}
      </div>
    </div>
    {#if inLibrary}
      <div class="dots">
        {#each libraryItems as it}
          <button class={["dot", activeSub === it.id && "on"]} onclick={() => onselect(it.id)} aria-label={it.label}></button>
        {/each}
      </div>
    {/if}
  </nav>
{:else}
<aside class="sidebar" data-tauri-drag-region>
  {#each groups as g}
    <div class="label">{g.label}</div>
    {#each g.items.filter((i) => !(mobile && i.id === "import")) as it}{@render row(it)}{/each}
    {#if g.label === "Library"}
      <!-- TODO: dialog nama koleksi -> api.collectionCreate -->
      <div class="sub">
        {#each collections as c}{@render row({ ...c, icon: "folder" })}{/each}
      </div>
    {/if}
  {/each}

  <div class="label">More</div>
  {#each more as it}{@render row(it)}{/each}
</aside>
{/if}

{#snippet row(it: Item)}
  <button class={["row", view === it.id && "active"]} onclick={() => onselect(it.id)}>
    <Icon name={it.icon} /><span>{it.label}</span>
  </button>
{/snippet}

<style>
  .sidebar { background: var(--sidebar); border-right: 1px solid var(--border); padding: 52px 14px 16px; overflow-y: auto; height: 100vh; }
  .label { margin: 22px 12px 6px; font-size: 13px; font-weight: 600; color: var(--muted); }
  .row { display: flex; align-items: center; gap: 12px; width: 100%; height: 34px; margin-bottom: 3px; padding: 0 12px; border-radius: 8px; font-weight: 500; text-align: left; }
  .row :global(svg) { color: var(--accent); }
  .row.active { background: var(--selected); }
  .sub { padding-left: 22px; }

  .topnav { background: var(--bg); padding-bottom: 4px; }
  .top { position: relative; display: flex; justify-content: center; padding: 10px 32px 4px; }
  .capsule { display: flex; align-items: center; gap: 2px; padding: 4px; background: var(--surface); border-radius: 999px; }
  .seg { height: 32px; padding: 0 17px; border-radius: 999px; font-size: 17px; font-weight: 600; color: var(--muted); white-space: nowrap; }
  .seg.on { background: var(--seg-active); color: var(--text); }
  .dots { display: flex; justify-content: center; padding: 12px 0 4px; }
  .dot { position: relative; width: 28px; height: 24px; }
  .dot::after { content: ""; position: absolute; left: 50%; top: 50%; width: 7px; height: 7px; border-radius: 4px; background: var(--muted); opacity: 0.5; transform: translate(-50%, -50%); transition: width 0.2s, opacity 0.2s; }
  .dot.on::after { width: 18px; opacity: 1; background: var(--text); }
</style>
