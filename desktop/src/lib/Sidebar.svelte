<script lang="ts">
  import Icon from "./Icon.svelte";

  let { view, query, onselect, onsearch }: {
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
        { id: "share", label: "Share", icon: "qrcode" },
        { id: "notes", label: "Notes", icon: "highlighter" },
      ],
    },
    {
      label: "Library",
      items: [
        { id: "all", label: "All", icon: "library" },
        { id: "want", label: "Want to Read", icon: "want" },
        { id: "finished", label: "Finished", icon: "finished" },
        { id: "books", label: "Books", icon: "book" },
        { id: "pdfs", label: "PDFs", icon: "pdf" },
        { id: "articles", label: "Articles", icon: "article" },
        { id: "loved", label: "Loved", icon: "heart" },
      ],
    },
  ];

  const more: Item[] = [
    { id: "deleted", label: "Recently Deleted", icon: "trash" },
  ];

  // TODO: isi dari api.collectionsList(); id berbentuk "collection:<id>"
  const collections: Item[] = [];
</script>

<aside class="sidebar" data-tauri-drag-region>
  {#each groups as g}
    <div class="label">{g.label}</div>
    {#each g.items as it}{@render row(it)}{/each}
  {/each}

  <div class="label">Collections &amp; Tags</div>
  {#each collections as it}{@render row(it)}{/each}
  <!-- TODO: dialog nama koleksi -> api.collectionCreate -->
  <button class="row">
    <Icon name="plus" /><span>New Collection</span>
  </button>

  <div class="label">More</div>
  {#each more as it}{@render row(it)}{/each}
</aside>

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
</style>
