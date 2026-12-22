<script lang="ts">
  import { Format, checkPermissions, requestPermissions, scan } from "@tauri-apps/plugin-barcode-scanner";
  import Page from "./Page.svelte";
  import { api } from "./api";
  import { syncImported } from "./imported";

  let { title }: { title: string } = $props();
  let busy = $state(false);
  let message = $state("");

  async function connect() {
    busy = true;
    message = "";
    try {
      let camera = await checkPermissions();
      if (camera !== "granted") camera = await requestPermissions();
      if (camera !== "granted") throw new Error("Allow camera access for Leafbug in Settings.");
      const { content } = await scan({ windowed: false, formats: [Format.QRCode] });
      message = "Getting your books…";
      const r = await api.syncFromDesktop(content);
      await syncImported();
      message = `${r.added} added, ${r.skipped_duplicates} already here, ${r.failed.length} failed`;
    } catch (e) {
      message = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<Page {title}>
  <p class="hint">On your Mac, open Leafbug and choose Connect. Then scan the code. Both devices need the same Wi-Fi network.</p>
  <button onclick={connect} disabled={busy}>Scan QR Code</button>
  <p class="hint">{message}</p>
</Page>

<style>
  button { margin: 24px 0; padding: 12px 24px; border-radius: 999px; background: var(--accent); color: #fff; font-weight: 600; }
  button:disabled { opacity: 0.5; }
</style>
