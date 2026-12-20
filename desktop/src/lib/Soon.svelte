<script lang="ts">
  let { title, onback }: { title: string; onback?: () => void } = $props();
</script>

<section class="soon">
  {#if onback}<button class="back" onclick={onback} aria-label="Back">&#8249;</button>{/if}
  <h1>{title}</h1>
  <p>Coming soon.</p>
</section>

<style>
  .soon { padding: 52px 32px; }
  .back { font-size: 28px; line-height: 1; margin-bottom: 12px; color: var(--muted); }
  h1 { margin: 0 0 8px; font-size: 34px; }
  p { color: var(--muted); }
</style>
