<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { Format, cancel, checkPermissions, requestPermissions, scan } from "@tauri-apps/plugin-barcode-scanner";
  import Page from "./Page.svelte";
  import Icon from "./Icon.svelte";
  import { api } from "./api";
  import { syncImported } from "./imported";
  import { lastSync, markSynced } from "./lastSync.svelte";

  let { title, ondone }: { title: string; ondone?: () => void } = $props();

  type Phase = "idle" | "scanning" | "syncing" | "done" | "error";
  type Progress = {
    stage: string; done: number; total: number; added: number; skipped: number;
    failed: number; bytes: number; current: string; file_pct: number; removed: number;
  };
  const empty: Progress = { stage: "connecting", done: 0, total: 0, added: 0, skipped: 0, failed: 0, bytes: 0, current: "", file_pct: 0, removed: 0 };

  let phase = $state<Phase>("idle");
  let prog = $state<Progress>({ ...empty });
  let note = $state("");
  let failed = $state<string[]>([]);
  const lists = ["Continue Reading", "Want to Read", "Favorites", "Finished", "Collections", "Stats"];
  const listFailed = (name: string) => failed.some((f) => f.startsWith(`${name}:`));
  const badBooks = $derived(failed.filter((f) => !lists.some((name) => f.startsWith(`${name}:`))));
  let stopped = false;
  let openTimer: ReturnType<typeof setTimeout> | undefined;

  const status = $derived.by(() => {
    switch (phase) {
      case "idle": return "READY TO SCAN";
      case "scanning": return "LOOKING FOR CODE";
      case "syncing":
        if (prog.stage === "lists") return `SYNCING ${prog.current.toUpperCase()}`;
        return prog.total ? `RECEIVING ${Math.min(prog.done + 1, prog.total)} OF ${prog.total}` : "CONNECTING TO MAC";
      case "done":
        return failed.length ? "SYNC UNSUCCESSFUL" : "DONE - IPAD AND MAC ARE UP TO DATE";
      default: return "SYNC UNSUCCESSFUL";
    }
  });
  const pct = $derived(
    prog.total ? Math.min(100, ((prog.done + (prog.done < prog.total ? prog.file_pct : 0)) / prog.total) * 100) : 0,
  );
  // 100% only once everything, books and lists, has synced
  const percent = $derived.by(() => {
    if (phase !== "done") return Math.min(99, Math.floor(pct));
    if (!failed.length) return 100;
    return prog.total ? Math.min(99, Math.floor(((prog.total - badBooks.length) / prog.total) * 100)) : 0;
  });
  const rows = [["Books", "Continue Reading", "Want to Read", "Favorites"], ["Finished", "Collections", "Stats"]];
  const label = (name: string) => {
    if (name === "Books") return prog.total ? `${prog.total} Books` : "Books";
    return name === "Continue Reading" ? "Reading Progress" : name;
  };
  const isBad = (name: string) => phase === "done" && (name === "Books" ? badBooks.length > 0 : listFailed(name));
  const isDim = (name: string) => {
    if (phase !== "syncing") return false;
    if (prog.stage !== "lists") return name !== "Books";
    return name.toLowerCase() !== prog.current.toLowerCase();
  };

  // Kamera tampil di belakang halaman; halaman dibuat transparan hanya di kotak pemindai.
  function showCamera(on: boolean) {
    document.documentElement.toggleAttribute("data-scanning", on);
  }

  async function start() {
    clearTimeout(openTimer);
    note = "";
    stopped = false;
    try {
      let camera = await checkPermissions();
      if (camera !== "granted") camera = await requestPermissions();
      if (camera !== "granted") throw new Error("Allow camera access for Leafbug in Settings.");
      phase = "scanning";
      showCamera(true);
      const { content } = await scan({ windowed: true, formats: [Format.QRCode] });
      showCamera(false);
      prog = { ...empty };
      phase = "syncing";
      // keep the iPad's screen on while syncing
      const awake = await navigator.wakeLock?.request("screen").catch(() => null);
      const r = await api.syncFromDesktop(content).finally(() => awake?.release());
      await syncImported();
      if (!r.failed.length) markSynced();
      prog = { ...prog, stage: "done", done: prog.total, added: r.added, skipped: r.skipped_duplicates, failed: r.failed.length, removed: r.removed ?? 0, current: "" };
      failed = r.failed;
      note = "";
      phase = "done";
      // semua buku sukses diterima: tunjukkan hasilnya sebentar, lalu buka Library
      if (!r.failed.length) openTimer = setTimeout(() => ondone?.(), 3000);
    } catch (e) {
      showCamera(false);
      if (stopped) {
        phase = "idle";
        return;
      }
      note = String(e).replace(/^Error: /, "");
      phase = "error";
    }
  }

  async function stop() {
    stopped = true;
    showCamera(false);
    phase = "idle";
    try {
      await cancel();
    } catch {}
  }

  onMount(() => {
    const off = listen<Progress>("sync-progress", (e) => (prog = e.payload));
    return () => {
      clearTimeout(openTimer);
      off.then((f) => f());
      if (phase === "scanning") {
        stopped = true;
        cancel().catch(() => {});
      }
      showCamera(false);
    };
  });
</script>

<Page {title}>
  <div class="wrap">
    <div class="center">
      {#if phase === "syncing" || phase === "done"}
        <h2 class="big"><span>{phase === "syncing" ? "Syncing with" : failed.length ? "Sync unsuccessful with" : "In sync with"}</span>Leafbug for Mac.</h2>
        <div class="count"><b>{percent}</b><i>%</i></div>
        <div class="bar"><div class={["fill", phase === "syncing" && !prog.total && "wait"]} style:width={phase === "syncing" && !prog.total ? undefined : `${percent}%`}></div></div>
        <div class="items">
          {#each rows as row}
            <p>
              {#each row as name, i}{#if i}<i aria-hidden="true">·</i>{/if}<span class={{ dim: isDim(name), bad: isBad(name) }}>{label(name)}</span>{/each}
            </p>
          {/each}
        </div>
        <p class="when">{phase === "syncing" ? "Keep both devices nearby" : lastSync()}</p>
        {#if phase === "done"}
          {#if failed.length}
            {#each badBooks.slice(0, 3) as f}<p class="detail">{f}</p>{/each}
            <p class="detail">Keep both devices awake on the same Wi-Fi, then try again.</p>
          {/if}
          <button class="btn" onclick={start}>{failed.length ? "Try Again" : "Scan Again"}</button>
        {/if}
      {:else}
        <div class={["frame", phase === "scanning" && "live"]}>
          <svg class="corners" viewBox="0 0 100 100" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true">
            <path d="M4 24V12a8 8 0 0 1 8-8h12" /><path d="M76 4h12a8 8 0 0 1 8 8v12" />
            <path d="M96 76v12a8 8 0 0 1-8 8H76" /><path d="M24 96H12a8 8 0 0 1-8-8V76" />
          </svg>
          {#if phase !== "scanning"}<Icon name="qrcode" size={72} />{/if}
        </div>

        {#if phase === "error"}<h2>Sync unsuccessful.</h2>{:else}<h2><span>Scan the code on</span>Leafbug for Mac</h2>{/if}
        <p>Open Leafbug on your Mac and choose Sync, then point the camera at the code. Both devices need to be on the same Wi-Fi network.</p>
        <p class="detail">{lastSync()}</p>

        {#if phase === "scanning"}
          <button class="btn gray" onclick={stop}>Cancel</button>
        {:else}
          <button class="btn" onclick={start}>Scan QR Code</button>
        {/if}
        {#if note}<p class="detail">{note}</p>{/if}
      {/if}
    </div>

    <div class={["status", phase, failed.length && phase === "done" && "error"]}><span aria-hidden="true">△</span> {status}</div>
  </div>
</Page>

<style>
  .wrap { min-height: calc(100vh - 150px); display: flex; flex-direction: column; }
  .center { width: 100%; max-width: 520px; margin: auto; padding: 8px 0 24px; display: flex; flex-direction: column; align-items: center; }
  .center > :not(.frame) { position: relative; z-index: 2; }

  .frame { position: relative; z-index: 1; width: 300px; height: 300px; display: grid; place-items: center; border-radius: 28px; background: var(--surface); color: var(--muted); }
  .corners { position: absolute; inset: 14px; width: calc(100% - 28px); height: calc(100% - 28px); color: rgba(255, 255, 255, 0.45); }
  .frame.live { background: transparent; box-shadow: 0 0 0 100vmax var(--bg); }
  .frame.live .corners { color: #fff; }

  h2 { margin: 28px 0 12px; font-size: 26px; line-height: 1.2; text-align: center; letter-spacing: -0.01em; }
  h2 span { display: block; color: var(--muted); }
  h2.big { margin: 0 0 28px; font-size: 38px; line-height: 1.12; letter-spacing: -0.02em; }
  p { margin: 0; max-width: 440px; font-size: 15px; line-height: 1.4; text-align: center; color: var(--muted); }
  .detail { margin-top: 14px; font-size: 14px; }

  .count { display: flex; align-items: baseline; gap: 10px; line-height: 1; }
  .count b { font-size: 96px; font-weight: 200; letter-spacing: -0.03em; font-variant-numeric: tabular-nums; }
  .count i { font-size: 34px; font-style: normal; color: var(--muted); font-weight: 300; }
  .bar { width: 100%; height: 8px; margin: 24px 0 18px; border-radius: 999px; background: var(--surface); overflow: hidden; }
  .fill { height: 100%; border-radius: 999px; background: #fff; transition: width 0.2s ease-out; }
  .fill.wait { width: 30%; animation: slide 1.1s ease-in-out infinite alternate; }
  @keyframes slide { from { margin-left: 0; } to { margin-left: 70%; } }
  .items { font-size: 12px; line-height: 2; letter-spacing: 0.18em; text-transform: uppercase; }
  .items p { max-width: none; font-size: inherit; line-height: inherit; }
  .items span { white-space: nowrap; transition: color 0.2s; }
  .items i { margin: 0 0.6em; font-style: normal; }
  .items .dim { color: color-mix(in srgb, var(--muted) 45%, transparent); }
  .items .bad { color: #ff453a; }
  .when { margin-top: 16px; font-size: 14px; }

  .btn { margin-top: 24px; height: 44px; padding: 0 28px; border-radius: 999px; background: #0a84ff; color: #fff; font-size: 16px; font-weight: 600; }
  .btn.gray { background: var(--surface); color: var(--text); }

  .status { position: relative; z-index: 2; display: flex; gap: 14px; padding: 14px 20px; border-radius: 12px; background: #e9b65e; color: #1c1c1e; font-size: 12px; letter-spacing: 0.2em; }
  .status.idle { background: var(--surface); color: var(--muted); }
  .status.syncing { background: #0a84ff; color: #fff; }
  .status.done { background: #e1e4f6; color: #1c1c1e; }
  .status.error { background: #e5484d; color: #fff; }
</style>
