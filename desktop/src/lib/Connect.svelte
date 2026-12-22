<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "./api";

  let qr = $state("");
  let status = $state("idle");
  let error = $state("");

  onMount(() => {
    api.startSession()
      .then((s) => (qr = `data:image/svg+xml,${encodeURIComponent(s.qr_svg)}`))
      .catch((e) => (error = String(e)));
    const timer = setInterval(async () => (status = await api.sessionStatus()), 1000);
    return () => clearInterval(timer);
  });
</script>


<div class="share">
  <div class="body">
    <div class="card">
      {#if qr}<img src={qr} alt="Pairing QR code" />{/if}
    </div>
    <h1><span>Scan with</span>Leafbug Companion</h1>
    {#if error}<p>{error}</p>{/if}
    <p>Open the app on your iPad and point the camera at this code. Both devices need to be on the same Wi-Fi network. Keep your iPad unlocked until the transfer finishes.</p>
  </div>
  <div class="status"><span aria-hidden="true">△</span> {status === "connected" ? "IPAD CONNECTED" : "WAITING FOR DEVICE"}</div>
</div>

<style>
  .share {
    flex: 1; height: 100%; box-sizing: border-box; padding: 0 24px 20px;
    display: flex; flex-direction: column; background: #1c1c1e; color: #fff;
  }
  .body {
    flex: 1; display: flex; flex-direction: column;
    align-items: center; justify-content: center;
  }
  .card { background: #fff; padding: 22px; border-radius: 16px; line-height: 0; }
  img { width: 200px; height: 200px; }
  h1 { margin: 20px 0 14px; font-size: 22px; line-height: 1.2; text-align: center; }
  h1 span { display: block; color: #8e8e93; }
  p { margin: 0; max-width: 360px; font-size: 12px; line-height: 1.35; text-align: center; color: #8e8e93; }
  .status {
    display: flex; gap: 14px; padding: 14px 20px; background: #e9b65e;
    color: #1c1c1e; font-size: 11px; letter-spacing: 0.2em;
  }
</style>
