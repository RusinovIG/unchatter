<script lang="ts">
  import { invoke, isTauri } from "@tauri-apps/api/core";

  const version = isTauri() ? invoke<string>("app_version") : null;
</script>

<main>
  <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    stroke-width="1.5" stroke-linecap="round" aria-hidden="true">
    <rect x="1.5" y="5" width="21" height="14" rx="3" />
    <path d="M6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8" />
  </svg>
  <h1>Unchatter</h1>
  <p>Keyboard filtering is not implemented yet.</p>
  <small>
    {#if version}
      {#await version}Connecting…{:then value}Desktop · v{value}{:catch}Rust backend unavailable{/await}
    {:else}
      Browser preview
    {/if}
  </small>
</main>

<style>
  :global(body) {
    margin: 0;
    color-scheme: light dark;
    background: light-dark(#f7f8fa, #191b20);
    color: light-dark(#20232a, #f7f8fa);
    font: 15px system-ui, sans-serif;
  }
  main {
    min-height: 100vh;
    display: grid;
    place-content: center;
    justify-items: center;
    text-align: center;
  }
  svg { color: light-dark(#375aca, #93adff); }
  h1 { margin: 8px 0; letter-spacing: -0.04em; }
  p { margin: 0 16px 24px; }
  small { opacity: 0.7; }
</style>
