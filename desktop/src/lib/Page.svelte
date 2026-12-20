<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let { title, onback, actions, children, rule = true }: {
    title: string;
    onback?: () => void;
    actions?: Snippet;
    children: Snippet;
    rule?: boolean;
  } = $props();

  let compact = $state(false);
  function onscroll(e: Event) {
    compact = (e.currentTarget as HTMLElement).scrollTop > 48;
  }
</script>

<section class="page">
  <header class="bar" data-tauri-drag-region>
    <button class={["back", !onback && "hidden"]} onclick={onback} aria-label="Back">
      <Icon name="back" size={22} />
    </button>
    <span class={["mini", compact && "show"]}>{title}</span>
    <div class="actions">{@render actions?.()}</div>
  </header>

  <div class="scroll" {onscroll}>
    <h1>{title}</h1>
    {#if rule}<hr />{/if}
    {@render children()}
  </div>
</section>

<style>
  .page { display: flex; flex-direction: column; height: 100vh; min-width: 0; }
  .bar { display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; height: 52px; padding: 0 20px; flex: none; }
  .back { width: 32px; height: 32px; display: grid; place-items: center; border-radius: 50%; color: var(--muted); justify-self: start; }
  .back:hover { color: var(--text); background: var(--surface); }
  .back.hidden { visibility: hidden; }
  .mini { font-weight: 600; opacity: 0; transition: opacity 0.15s; pointer-events: none; }
  .mini.show { opacity: 1; }
  .actions { justify-self: end; }
  .scroll { flex: 1; overflow-y: auto; padding: 0 40px 48px; }
  h1 { margin: 6px 0 14px; font-size: 32px; font-weight: 700; letter-spacing: -0.01em; }
  hr { border: 0; border-top: 1px solid var(--border); margin: 0 0 28px; }
</style>
