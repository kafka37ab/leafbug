<script lang="ts">
  let { seconds }: { seconds: (d: Date) => number } = $props();

  const today = new Date();
  const start = new Date(today.getFullYear(), today.getMonth(), today.getDate() - today.getDay() - 52 * 7);

  const days = $derived(Array.from({ length: 52 * 7 + today.getDay() + 1 }, (_, i) => {
    const min = seconds(new Date(start.getFullYear(), start.getMonth(), start.getDate() + i)) / 60;
    const level = min < 1 ? 0 : min < 10 ? 1 : min < 25 ? 2 : min < 45 ? 3 : 4;
    return { x: 32 + Math.floor(i / 7) * 14, y: 18 + (i % 7) * 14, level };
  }));
  const active = $derived(days.filter((d) => d.level > 0).length);

  const monthAt = (w: number) =>
    new Date(start.getFullYear(), start.getMonth(), start.getDate() + w * 7)
      .toLocaleString("en", { month: "short" });
  const months = Array.from({ length: 51 }, (_, w) => w)
    .filter((w) => (w === 0 ? monthAt(0) === monthAt(2) : monthAt(w) !== monthAt(w - 1)))
    .map((w) => ({ x: 32 + w * 14, name: monthAt(w) }));
</script>

<div class="card">
  <h3>{active} reading days in the past 12 months</h3>
  <svg viewBox="0 0 774 116" role="img" aria-label="Reading activity for the last year">
    {#each months as m}<text x={m.x} y="10">{m.name}</text>{/each}
    <text x="0" y="41">Mon</text>
    <text x="0" y="69">Wed</text>
    <text x="0" y="97">Fri</text>
    {#each days as d}
      <rect class="l{d.level}" x={d.x} y={d.y} width="11" height="11" rx="2.5" />
    {/each}
  </svg>
  <div class="legend">
    Less
    {#each [0, 1, 2, 3, 4] as l}
      <svg viewBox="0 0 11 11" aria-hidden="true"><rect class="l{l}" width="11" height="11" rx="2.5" /></svg>
    {/each}
    More
  </div>
</div>

<style>
  .card { margin-top: 16px; padding: 18px 20px; border-radius: 14px; background: var(--surface); }
  h3 { margin: 0 0 14px; font-size: 15px; font-weight: 600; }
  svg { display: block; width: 100%; }
  text { font-size: 10px; fill: #8e8e93; }
  .l0 { fill: rgba(128, 128, 128, 0.18); }
  .l1 { fill: #0e4429; }
  .l2 { fill: #006d32; }
  .l3 { fill: #26a641; }
  .l4 { fill: #39d353; }
  .legend { display: flex; justify-content: flex-end; align-items: center; gap: 4px; margin-top: 10px; font-size: 11px; color: #8e8e93; }
  .legend svg { width: 11px; height: 11px; }
</style>
