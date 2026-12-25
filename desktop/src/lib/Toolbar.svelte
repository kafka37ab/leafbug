<script lang="ts">
  let { layout, setLayout, changeSize, size, epub }: {
    layout: "two" | "wide" | "scroll"; setLayout: (m: "two" | "wide" | "scroll") => void;
    changeSize: (step: number) => void; size: number; epub: boolean;
  } = $props();

  const themes = [
    { id: "light", label: "Light", bg: "#ffffff", text: "#1d1d1f", muted: "#6e6e73", border: "#e5e5e7" },
    { id: "sepia", label: "Cream", bg: "#f4ecd8", text: "#433422", muted: "#8a7a63", border: "#e0d5ba" },
    { id: "dark", label: "Dark grey", bg: "#3a3a3c", text: "#e5e5e7", muted: "#a1a1a6", border: "#505053" },
  ];
  const vars = ["bg", "text", "muted", "border"] as const;
  // two presets; Cmd +/- fine-tunes from there
  const small = $derived(epub ? 110 : 100);
  const big = $derived(epub ? 160 : 150);
  const isBig = $derived(size >= (small + big) / 2);

  let theme = $state(localStorage.getItem("readerTheme") || "dark");

  $effect(() => {
    const t = themes.find((x) => x.id === theme) ?? themes[2];
    const root = document.documentElement;
    for (const v of vars) root.style.setProperty(`--${v}`, t[v]);
    root.dataset.theme = t.id;
    localStorage.setItem("readerTheme", t.id);
    return () => { for (const v of vars) root.style.removeProperty(`--${v}`); };
  });
</script>

<div class="bar">
  <div class="group">
    {#each themes as t}
      <button title={t.label} aria-label={t.label} onclick={() => (theme = t.id)}>
        <i class:on={theme === t.id} style="background:{t.bg}"></i>
      </button>
    {/each}
  </div>
  <div class="group">
    <button title="Small text" style="font-size:13px" class:on={!isBig} onclick={() => changeSize(small - size)}>A</button>
    <button title="Big text" style="font-size:20px" class:on={isBig} onclick={() => changeSize(big - size)}>A</button>
  </div>
  {#if epub}
    <div class="group">
      <button title="Continuous scroll" aria-label="Continuous scroll" class:on={layout === "scroll"} onclick={() => setLayout("scroll")}>
        <svg viewBox="0 0 20 16"><path d="M5 1v4h10V1M5 15v-4h10v4M3 8h14"/></svg>
      </button>
      <button title="One page" aria-label="One page" class:on={layout === "wide"} onclick={() => setLayout("wide")}>
        <svg viewBox="0 0 20 16"><rect x="5" y="1" width="10" height="14" rx="1.5"/></svg>
      </button>
      <button title="Two pages" aria-label="Two pages" class:on={layout === "two"} onclick={() => setLayout("two")}>
        <svg viewBox="0 0 20 16"><rect x="1" y="1" width="8" height="14" rx="1.5"/><rect x="11" y="1" width="8" height="14" rx="1.5"/></svg>
      </button>
    </div>
  {/if}
</div>

<style>
  .bar { display: flex; gap: 16px; }
  .group { display: flex; gap: 2px; align-items: center; }
  button { display: grid; place-items: center; width: 30px; height: 28px; border-radius: 6px; color: var(--muted); }
  button:hover, button.on { background: var(--border); color: var(--text); }
  i { width: 18px; height: 18px; border-radius: 50%; border: 1px solid #8e8e93; }
  i.on { outline: 2px solid #0a84ff; outline-offset: 2px; }
  svg { width: 20px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.5; }
</style>
