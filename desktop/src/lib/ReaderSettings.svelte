<script lang="ts">
  // TODO: ukuran font, jenis font, tinggi baris
  function setTheme(t: "light" | "dark" | "sepia") {
    document.documentElement.dataset.theme = t;
  }
</script>

<div class="settings">
  <button onclick={() => setTheme("light")}>Light</button>
  <button onclick={() => setTheme("dark")}>Dark</button>
  <button onclick={() => setTheme("sepia")}>Sepia</button>
</div>

<style>
  .settings { display: flex; gap: 6px; }
</style>
