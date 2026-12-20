<script lang="ts">
  import ReaderSettings from "./ReaderSettings.svelte";
  // TODO: muat buku via api.bookOpen(bookId);
  //       EPUB -> epubjs (rendition), PDF -> pdfjs-dist; restore & simpan progres
  let { bookId, onclose }: { bookId: number; onclose: () => void } = $props();

  // Kembalikan tema aplikasi saat Reader ditutup.
  $effect(() => () => {
    delete document.documentElement.dataset.theme;
  });
</script>

<div class="reader">
  <header data-tauri-drag-region>
    <button onclick={onclose}>← Back</button>
    <span>Book #{bookId}</span>
    <ReaderSettings />
  </header>
  <div class="stage"><!-- tempat render EPUB/PDF --></div>
</div>

<style>
  .reader { display: grid; grid-template-rows: auto 1fr; height: 100vh; }
  header { display: flex; align-items: center; gap: 12px; padding: 12px 16px 12px 84px; border-bottom: 1px solid var(--border); }
  header span { flex: 1; color: var(--muted); }
  .stage { overflow: auto; }
</style>
