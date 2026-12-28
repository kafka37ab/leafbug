<script lang="ts">
  import { isFav } from "./favorites.svelte";
  import { isWant } from "./want.svelte";
  import { lib } from "./version.svelte";
  import { isFinished } from "./finished";
  import Page from "./Page.svelte";
  import Cover from "./Cover.svelte";
  import Activity from "./Activity.svelte";
  import { sample } from "./sample";
  import { api } from "./api";

  let { title, onback, onopen, onnavigate }: {
    title: string;
    onback?: () => void;
    onopen: (id: number) => void;
    onnavigate: (view: string) => void;
  } = $props();

  // TODO: data nyata (api.listRecent, api.getProgress) + target harian dari pengaturan
  // acak 8 buku yang belum dibaca; berganti tiap kali Home dibuka
  // random order, fixed until Home is opened again
  const rank = new Map<number, number>();
  const order = (id: number) => rank.get(id) ?? rank.set(id, Math.random()).get(id)!;
  const explore = $derived.by(() => {
    void lib.v;
    return sample
      .filter((b) => b.percent === 0 && !b.readAt && !isFinished(b.id) && !isWant(b) && !isFav(b))
      .sort((a, b) => order(a.id) - order(b.id))
      .slice(0, 10);
  });
  const continueReading = $derived.by(() => {
    void lib.v;
    return sample
      .filter((b) => b.percent > 0 && b.percent < 100 && !isFinished(b.id))
      .sort((a, b) => (b.readAt ?? 0) - (a.readAt ?? 0))
      .map((b) => ({ ...b }));
  });

  let days = $state(new Map<string, number>());
  let pagesRead = $state(0);
  api.getStats().then((s) => {
    days = new Map(s.days.map((d) => [d.day, d.seconds]));
    pagesRead = s.pages;
  }).catch(console.error);

  const now = new Date();
  const ago = (n: number) => new Date(now.getFullYear(), now.getMonth(), now.getDate() - n);
  const seconds = (d: Date) =>
    days.get(`${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`) ?? 0;

  const stats = $derived.by(() => {
    void lib.v;
    // streak may end yesterday, so it is not lost before today's reading
    let streak = 0;
    for (let n = seconds(ago(0)) >= 60 ? 0 : 1; seconds(ago(n)) >= 60; n++) streak++;
    // week starts on Monday
    let week = 0;
    for (let n = 0; n <= (now.getDay() + 6) % 7; n++) week += seconds(ago(n));
    const finished = sample.filter((b) => {
      const at = localStorage.getItem(`finished:${b.id}`);
      return at !== null && new Date(at).getFullYear() === now.getFullYear();
    }).length;
    return [
      { label: "Day Streak", value: String(streak) },
      { label: "This Week", value: `${Math.floor(week / 60)} min` },
      { label: "Finished This Year", value: String(finished) },
      { label: "Pages Read", value: String(pagesRead) },
    ];
  });
</script>

<Page {title} {onback} rule={false}>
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
    <Activity {seconds} />
  </section>

  <div class="band">
    <h2>Continue Reading</h2>
    <div class="row">
      {#each continueReading as b (b.id)}
        <button class="item" onclick={() => onopen(b.id)}>
          <Cover book={b} />
          <span class="pct">{b.percent}%</span>
        </button>
      {/each}
    </div>

    <h2 class="gap">More to Explore</h2>
    <div class="row">
      {#each explore as b (b.id)}
        <button class="item" onclick={() => onopen(b.id)}>
          <Cover book={b} />
        </button>
      {/each}
    </div>
  </div>
</Page>

<style>
  h2 { margin: 0 0 16px; font-size: 22px; font-weight: 700; }
  .gap { margin-top: 40px; }

  .band { margin: 0 -40px; padding: 28px 40px 36px; background: var(--surface); }

  .row { display: flex; gap: 24px; overflow-x: auto; padding-bottom: 8px; }
  .item { flex: none; width: 150px; text-align: left; }
  .pct { display: block; margin-top: 8px; color: var(--muted); font-size: 13px; }

  .sub { margin: -8px 0 18px; color: var(--muted); }

  .stats { margin: 0 0 32px; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: 16px; }
  .tile { padding: 20px; border-radius: 14px; background: var(--surface); }
  .num { font-size: 32px; font-weight: 700; letter-spacing: -0.02em; }
  .lbl { margin-top: 4px; color: var(--muted); font-size: 14px; }

  :global(section.page > .scroll:has(> .band)) { padding-bottom: 0; }

  .row { scrollbar-width: none; }
  .row::-webkit-scrollbar { display: none; }

  :global(section.page > .scroll:has(> .band)) { scrollbar-width: none; }
  :global(section.page > .scroll:has(> .band)::-webkit-scrollbar) { display: none; }
</style>
