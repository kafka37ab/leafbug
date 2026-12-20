<script lang="ts">
  import Page from "./Page.svelte";
  // TODO: api.listAnnotations(null), dikelompokkan per buku
  let { title, onback }: { title: string; onback?: () => void } = $props();
</script>

<Page {title} {onback}>
  <p class="hint">Your highlights and notes will appear here.</p>
</Page>
