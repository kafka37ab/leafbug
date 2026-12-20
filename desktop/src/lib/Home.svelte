<script lang="ts">
  import Page from "./Page.svelte";
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import { sample } from "./sample";

  let { title, onback, onopen, onnavigate }: {
    title: string;
    onback?: () => void;
    onopen: (id: number) => void;
    onnavigate: (view: string) => void;
  } = $props();

  // TODO: data nyata (api.listRecent, api.getProgress) + target harian dari pengaturan
  const explore = [
    { id: "books", label: "Books", items: sample.filter((b) => b.format === "epub").slice(0, 3) },
    { id: "pdfs", label: "PDFs", items: sample.filter((b) => b.format === "pdf").slice(0, 3) },
  ];
  const continueReading = sample.filter((b) => b.percent > 0 && b.percent < 100);

  const goalMinutes = 5;
  const readSeconds = 0;
  const pct = Math.min(100, (readSeconds / (goalMinutes * 60)) * 100);
  const clock = `${Math.floor(readSeconds / 60)}:${String(readSeconds % 60).padStart(2, "0")}`;

  let goals = $state<HTMLElement>();

  // TODO: streak, menit mingguan, dan halaman dari sesi baca nyata (api)
  const stats = [
    { label: "Day Streak", value: "0" },
    { label: "This Week", value: "0 min" },
    { label: "Finished This Year", value: String(sample.filter((b) => b.percent === 100).length) },
    { label: "Pages Read", value: "0" },
  ];
</script>

<Page {title} {onback} rule={false}>
  <button class="banner" onclick={() => goals?.scrollIntoView({ behavior: "smooth" })}>
    <Icon name="ring" size={22} />
    <span>New! Read more with daily reading goals.</span>
  </button>

  <div class="band">
    <h2>More to Explore</h2>
    <div class="cards">
      {#each explore as c}
        <button class="card" onclick={() => onnavigate(c.id)}>
          <span class="label">{c.label}</span>
          <span class="stack">
            {#each c.items as b (b.id)}<span class="c"><Cover book={b} /></span>{/each}
          </span>
        </button>
      {/each}
    </div>

    <button class="h2link" onclick={() => onnavigate("all")}>
      <span>Continue Reading</span><Icon name="next" size={18} />
    </button>
    <div class="row">
      {#each continueReading as b (b.id)}
        <button class="item" onclick={() => onopen(b.id)}>
          <Cover book={b} />
          <span class="pct">{b.percent}%</span>
        </button>
      {/each}
    </div>
  </div>

  <section class="goals" bind:this={goals}>
    <h2>Reading Goals</h2>
    <p class="sub">Set a goal and make reading a daily habit.</p>
    <div class="gcard">
      <button class="gear" aria-label="Goal settings"><Icon name="sliders" size={22} /></button>
      <svg class="arc" viewBox="0 0 400 200" aria-hidden="true">
        <path d="M 20 200 A 180 180 0 0 1 380 200" pathLength="100" fill="none" stroke="var(--bg)" stroke-width="14" stroke-linecap="round" />
        <path d="M 20 200 A 180 180 0 0 1 380 200" pathLength="100" fill="none" stroke="var(--accent)" stroke-width="14" stroke-linecap="round" stroke-dasharray="{pct} 100" />
      </svg>
      <div class="center">
        <div class="cap">Today's Reading</div>
        <div class="time">{clock}</div>
        <div class="of">of your {goalMinutes}-minute goal</div>
        <button class="pill" onclick={() => onnavigate("all")}>Open Library</button>
      </div>
    </div>
  </section>

  <section class="stats">
    <h2>Stats</h2>
    <p class="sub">Your reading at a glance.</p>
    <div class="tiles">
      {#each stats as s}
        <div class="tile">
          <div class="num">{s.value}</div>
          <div class="lbl">{s.label}</div>
        </div>
      {/each}
    </div>
  </section>
</Page>

<style>
  h2 { margin: 0 0 16px; font-size: 22px; font-weight: 700; }
  .banner { display: flex; align-items: center; gap: 10px; margin: 0 0 28px; color: var(--accent); font-weight: 600; }
  .banner :global(svg) { color: var(--muted); }

  .band { margin: 0 -40px; padding: 28px 40px 36px; background: var(--surface); }
  .cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(380px, 1fr)); gap: 28px; }
  .card { position: relative; display: flex; align-items: center; height: 260px; overflow: hidden; padding: 0 28px; border-radius: 14px; background: var(--sidebar); text-align: left; }
  .label { font-size: 18px; font-weight: 700; }
  .stack { position: absolute; right: -28px; bottom: 0; display: flex; align-items: flex-end; }
  .stack .c { width: 132px; flex: none; margin-left: -14px; }

  .h2link { display: flex; align-items: center; gap: 4px; margin: 40px 0 16px; font-size: 22px; font-weight: 700; }
  .h2link :global(svg) { color: var(--muted); }
  .row { display: flex; gap: 24px; overflow-x: auto; padding-bottom: 8px; }
  .item { flex: none; width: 150px; text-align: left; }
  .pct { display: block; margin-top: 8px; color: var(--muted); font-size: 13px; }

  .goals { margin-top: 40px; }
  .sub { margin: -8px 0 18px; color: var(--muted); }
  .gcard { position: relative; display: grid; place-items: end center; height: 340px; overflow: hidden; border-radius: 16px; background: var(--surface); }
  .gear { position: absolute; top: 16px; right: 18px; color: var(--muted); z-index: 1; }
  .gear:hover { color: var(--text); }
  .arc { position: absolute; bottom: 0; left: 50%; width: min(480px, 90%); transform: translateX(-50%); }
  .center { position: relative; text-align: center; padding-bottom: 26px; }
  .cap { font-weight: 600; }
  .time { font-size: 56px; font-weight: 700; line-height: 1.1; letter-spacing: -0.02em; }
  .of { margin-bottom: 18px; font-size: 14px; }
  .pill { padding: 10px 28px; border-radius: 999px; background: var(--selected); font-weight: 600; }

  .stats { margin-top: 40px; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: 16px; }
  .tile { padding: 20px; border-radius: 14px; background: var(--surface); }
  .num { font-size: 32px; font-weight: 700; letter-spacing: -0.02em; }
  .lbl { margin-top: 4px; color: var(--muted); font-size: 14px; }
</style>
