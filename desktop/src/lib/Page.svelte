<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let { title, count, onback, actions, children, noScrollbar = false, onrename }: {
    title: string;
    count?: string;
    onback?: () => void;
    actions?: Snippet;
    onrename?: (name: string) => void;
    children: Snippet;
    rule?: boolean;
    noScrollbar?: boolean;
  } = $props();

  let editing = $state(false);
  let cancelled = false;
  function select(el: HTMLInputElement) {
    el.focus();
    el.select();
  }
  function finish(value: string) {
    editing = false;
    const name = value.trim();
    if (!cancelled && name && name !== title) onrename?.(name);
  }
</script>

<section class="page">
  <header class="bar" data-tauri-drag-region>
    {#if onback}
      <button class="back" onclick={onback} aria-label="Back">
        <Icon name="back" size={20} />
      </button>
    {/if}
    {#if editing}
      <input class="rename" value={title} size={Math.max(title.length, 8)} use:select aria-label="Collection name"
        onblur={(e) => finish(e.currentTarget.value)}
        onkeydown={(e) => {
          if (e.key === "Escape") cancelled = true;
          if (e.key === "Enter" || e.key === "Escape") e.currentTarget.blur();
        }} />
    {:else if onrename}
      <h1><button class="title" title="Rename" onclick={() => { cancelled = false; editing = true; }}>{title}</button></h1>
    {:else}
      <h1>{title}</h1>
    {/if}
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
  h1, .count, .actions, .rename { align-self: baseline; }
  .title { padding: 0; border: 0; background: none; color: inherit; font: inherit; letter-spacing: inherit; cursor: text; }
  .rename { width: min(360px, 50%); padding: 0 6px; border: 2px solid #0a84ff; border-radius: 8px; background: var(--surface); color: var(--text); font: 700 26px/32px inherit; font-family: inherit; }
  .count { color: var(--muted); font-size: 14px; font-weight: 600; }
  .scroll.bare { scrollbar-width: none; }
  .scroll.bare::-webkit-scrollbar { display: none; }
  /* no-ring */
  .rename, .rename:focus, .rename:focus-visible { border-color: transparent; outline: none; box-shadow: none; }
  /* rename-size */
  input.rename { box-sizing: border-box; width: auto; max-width: 50%; height: 36px; margin: 0 -8px; padding: 0 6px; font-family: inherit; font-size: 26px; font-weight: 700; line-height: 32px; letter-spacing: -0.01em; }
</style>
