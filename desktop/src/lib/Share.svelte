<script>
  // Dummy QR: a fixed pattern. It does not scan.
  const N = 33;
  const corners = [[0, 0], [N - 7, 0], [0, N - 7]];
  let path = "";

  for (let y = 0; y < N; y++) {
    for (let x = 0; x < N; x++) {
      const c = corners.find(([cx, cy]) =>
        x >= cx - 1 && x <= cx + 7 && y >= cy - 1 && y <= cy + 7);
      let on;
      if (c) {
        const ring = Math.max(Math.abs(x - c[0] - 3), Math.abs(y - c[1] - 3));
        on = ring <= 3 && ring !== 2;
      } else {
        on = ((x * 73856093) ^ (y * 19349663) ^ (x * y * 83492791)) % 7 < 3;
      }
      if (on) path += `M${x} ${y}h1v1h-1z`;
    }
  }
</script>

<div class="share">
  <div class="body">
    <div class="card">
      <svg viewBox="0 0 33 33" shape-rendering="crispEdges" role="img" aria-label="Sample QR code">
        <path d={path} fill="#111" />
      </svg>
    </div>
    <h1><span>Scan with</span>Leafbug Companion</h1>
    <p>Open the app on your phone or tablet and point the camera at this code. Both devices need to be on the same Wi-Fi network. Keep your device unlocked until the transfer finishes.</p>
  </div>
  <div class="status"><span aria-hidden="true">△</span> WAITING FOR DEVICE</div>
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
  svg { width: 200px; height: 200px; }
  h1 { margin: 20px 0 14px; font-size: 22px; line-height: 1.2; text-align: center; }
  h1 span { display: block; color: #8e8e93; }
  p { margin: 0; max-width: 360px; font-size: 12px; line-height: 1.35; text-align: center; color: #8e8e93; }
  .status {
    display: flex; gap: 14px; padding: 14px 20px; background: #e9b65e;
    color: #1c1c1e; font-size: 11px; letter-spacing: 0.2em;
  }
</style>
