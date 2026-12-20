<script lang="ts">
  import Page from "./Page.svelte";
  // TODO: dialog file/folder -> api.importBooks / scanFolder; QR dari api.startSession()
  let { title, onback }: { title: string; onback?: () => void } = $props();
</script>

<Page {title} {onback}>
  <p class="hint">Add books from files, a folder, or your iPhone.</p>
</Page>
