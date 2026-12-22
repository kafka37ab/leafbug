<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let { title, count, onback, actions, children, noScrollbar = false }: {
    title: string;
    count?: string;
    onback?: () => void;
    actions?: Snippet;
    children: Snippet;
    rule?: boolean;
    noScrollbar?: boolean;
  } = $props();
</script>

<section class="page">
  <header class="bar" data-tauri-drag-region>
    {#if onback}
      <button class="back" onclick={onback} aria-label="Back">
        <Icon name="back" size={20} />
      </button>
    {/if}
    <h1>{title}</h1>
    {#if count}<span class="count">{count}</span>{/if}
    <div class="actions">{@render actions?.()}</div>
  </header>

  <div class={["scroll", noScrollbar && "bare"]}>
    {@render children()}
  </div>
</section>

<style>
  .page { display: flex; flex-direction: column; height: 100vh; min-width: 0; }
  .bar { display: flex; align-items: center; gap: 12px; flex: none; padding: 62px 40px 14px; }
  .back { flex: none; width: 36px; height: 36px; display: grid; place-items: center; border-radius: 50%; background: var(--surface); color: var(--text); }
  .back:hover { background: var(--selected); }
  h1 { margin: 0; font-size: 26px; line-height: 36px; font-weight: 700; letter-spacing: -0.01em; }
  .actions { margin-left: auto; display: flex; align-items: center; gap: 8px; }
  .scroll { flex: 1; overflow-y: auto; padding: 8px 40px 48px; }
  h1, .count, .actions { align-self: baseline; }
  .count { color: var(--muted); font-size: 14px; font-weight: 600; }
  .scroll.bare { scrollbar-width: none; }
  .scroll.bare::-webkit-scrollbar { display: none; }
</style>
