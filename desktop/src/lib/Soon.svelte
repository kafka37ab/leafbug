<script lang="ts">
  import Page from "./Page.svelte";

  let { title, onback }: { title: string; onback?: () => void } = $props();
</script>

<Page {title} {onback}>
  <p>Coming soon.</p>
</Page>

<style>
  p { margin: 0; color: var(--muted); }
</style>
