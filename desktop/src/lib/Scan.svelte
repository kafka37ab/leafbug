<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { Format, cancel, checkPermissions, requestPermissions, scan } from "@tauri-apps/plugin-barcode-scanner";
  import Page from "./Page.svelte";
  import Icon from "./Icon.svelte";
  import { api } from "./api";
  import { syncImported } from "./imported";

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
  let stopped = false;
  let openTimer: ReturnType<typeof setTimeout> | undefined;

  const status = $derived.by(() => {
    switch (phase) {
      case "idle": return "READY TO SCAN";
      case "scanning": return "LOOKING FOR CODE";
      case "syncing":
        return prog.total ? `RECEIVING ${Math.min(prog.done + 1, prog.total)} OF ${prog.total}` : "CONNECTING TO MAC";
      case "done":
        return `DONE - ${prog.added} ${prog.added === 1 ? "BOOK" : "BOOKS"} RECEIVED` + (prog.removed ? ` - ${prog.removed} REMOVED` : "") + " FROM MAC";
      default: return "COULD NOT CONNECT";
    }
  });
  const pct = $derived(
    prog.total ? Math.min(100, ((prog.done + (prog.done < prog.total ? prog.file_pct : 0)) / prog.total) * 100) : 0,
  );
  const mb = $derived((prog.bytes / 1048576).toFixed(1));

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
      const r = await api.syncFromDesktop(content);
      await syncImported();
      prog = { ...prog, stage: "done", done: prog.total, added: r.added, skipped: r.skipped_duplicates, failed: r.failed.length, removed: r.removed ?? 0, current: "" };
      note = r.failed[0] ?? "";
      phase = "done";
      // semua buku sukses diterima: tunjukkan hasilnya sebentar, lalu buka Library
      if (!r.failed.length) openTimer = setTimeout(() => ondone?.(), 1600);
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
        <h2 class="big"><span>{phase === "done" ? "All received from" : "Receiving from"}</span>Leafbug for Mac{phase === "done" ? "." : ""}</h2>
        <div class="count"><b>{prog.done}</b><i>/ {prog.total || "…"}</i></div>
        <div class="bar"><div class={["fill", phase === "syncing" && !prog.total && "wait"]} style:width={prog.total || phase === "done" ? `${pct}%` : undefined}></div></div>
        <div class="stats">{mb} MB · {prog.skipped} DUPLICATES SKIPPED{prog.removed ? ` · ${prog.removed} REMOVED` : ""} · {prog.failed} FAILED</div>
        {#if phase === "syncing" && prog.current}<div class="now">{prog.current}</div>{/if}
        {#if note}<p class="detail">{note}</p>{/if}
        {#if phase === "done"}<button class="btn" onclick={start}>Scan Again</button>{/if}
      {:else}
        <div class={["frame", phase === "scanning" && "live"]}>
          <svg class="corners" viewBox="0 0 100 100" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true">
            <path d="M4 24V12a8 8 0 0 1 8-8h12" /><path d="M76 4h12a8 8 0 0 1 8 8v12" />
            <path d="M96 76v12a8 8 0 0 1-8 8H76" /><path d="M24 96H12a8 8 0 0 1-8-8V76" />
          </svg>
          {#if phase !== "scanning"}<Icon name="qrcode" size={72} />{/if}
        </div>

        <h2><span>Scan the code on</span>Leafbug for Mac</h2>
        <p>Open Leafbug on your Mac and choose Connect, then point the camera at the code. Both devices need to be on the same Wi-Fi network.</p>

        {#if phase === "scanning"}
          <button class="btn gray" onclick={stop}>Cancel</button>
        {:else}
          <button class="btn" onclick={start}>Scan QR Code</button>
        {/if}
        {#if note}<p class="detail">{note}</p>{/if}
      {/if}
    </div>

    <div class={["status", phase]}><span aria-hidden="true">△</span> {status}</div>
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
  .count b { font-size: 96px; font-weight: 300; letter-spacing: -0.03em; font-variant-numeric: tabular-nums; }
  .count i { font-size: 34px; font-style: normal; color: var(--muted); font-weight: 300; }
  .bar { width: 100%; height: 8px; margin: 24px 0 18px; border-radius: 999px; background: var(--surface); overflow: hidden; }
  .fill { height: 100%; border-radius: 999px; background: #fff; transition: width 0.2s ease-out; }
  .fill.wait { width: 30%; animation: slide 1.1s ease-in-out infinite alternate; }
  @keyframes slide { from { margin-left: 0; } to { margin-left: 70%; } }
  .stats { font-size: 12px; letter-spacing: 0.18em; color: var(--muted); text-align: center; }
  .now { max-width: 100%; margin-top: 14px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 14px; color: var(--muted); opacity: 0.8; }

  .btn { margin-top: 24px; height: 44px; padding: 0 28px; border-radius: 999px; background: #0a84ff; color: #fff; font-size: 16px; font-weight: 600; }
  .btn.gray { background: var(--surface); color: var(--text); }

  .status { position: relative; z-index: 2; display: flex; gap: 14px; padding: 14px 20px; border-radius: 12px; background: #e9b65e; color: #1c1c1e; font-size: 12px; letter-spacing: 0.2em; }
  .status.idle { background: var(--surface); color: var(--muted); }
  .status.syncing { background: #0a84ff; color: #fff; }
  .status.done { background: #e1e4f6; color: #1c1c1e; }
  .status.error { background: #e5484d; color: #fff; }
</style>
