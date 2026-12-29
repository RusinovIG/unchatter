<script lang="ts">
  import { onMount } from "svelte";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import { keys, names } from "./keys";
  import "./app.css";
  import KeyPicker from "./KeyPicker.svelte";

  type Settings = { delays: Record<number, number> };
  type Status = { label: string; allowed: boolean; blocked: number; paused: boolean };

  const desktop = isTauri();
  let status = $state<Status>();
  let delays = $state<Settings["delays"]>({});
  let selected = $state(49);
  let delay = $state<number | undefined>(40);
  let login = $state<boolean>();
  let ready = $state(!desktop);
  let busy = $state(false);
  let error = $state("");
  let connectionError = $state("");
  let configured = $derived(keys.filter((code) => delays[code] !== undefined));

  async function refresh() {
    if (!desktop) return;
    try {
      status = await invoke<Status>("status");
      connectionError = "";
    } catch (e) {
      connectionError = String(e);
    }
  }

  async function run(action: () => Promise<void>) {
    if (busy) return;
    busy = true;
    error = "";
    try {
      await action();
      await refresh();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  onMount(() => {
    if (!desktop) return;
    void refresh();
    void run(async () => {
      const settings = await invoke<Settings>("get_settings");
      delays = settings.delays;
      selected = configured[0] ?? 49;
      delay = delays[selected] ?? 40;
      ready = true;
      login = await invoke<boolean>("launch_at_login");
    });
    const timer = setInterval(refresh, 1000);
    return () => clearInterval(timer);
  });

  function selectKey(code: number) {
    selected = code;
    delay = delays[code] ?? 40;
  }

  const valid = $derived(
    delay !== undefined && Number.isInteger(delay) && delay >= 1 && delay <= 250,
  );
  function save(code: number, ms?: number) {
    const next = { ...delays };
    if (ms === undefined) delete next[code];
    else next[code] = ms;
    void run(async () => {
      if (desktop) await invoke("save_settings", { settings: { delays: next } });
      delays = next;
      if (code === selected) selectKey(code);
    });
  }
</script>

<main>
  <header>
    <svg
      aria-hidden="true"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
    >
      <rect x="1.5" y="5" width="21" height="14" rx="3" />
      <path d="M6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8" />
    </svg>
    <h1>Unchatter</h1>
    <div class="metric"><strong>{status?.blocked ?? 0}</strong> blocked this session</div>
  </header>

  {#if error || connectionError}
    <p role="alert">{error || connectionError}</p>
  {/if}

  <section class="panel summary">
    <div class="between">
      <strong role="status" class={["status", { active: status?.label === "Active" }]}>
        {desktop ? (status?.label ?? "Connecting…") : "Browser preview · changes are temporary"}
      </strong>
      {#if status}
        <button
          disabled={busy || (!configured.length && !status.paused)}
          onclick={() => run(() => invoke("toggle_pause"))}
        >
          {status.paused ? "Resume" : "Pause"}
        </button>
      {/if}
    </div>
    {#if status && !status.allowed}
      <p>Allow Accessibility access to filter duplicate presses. Typed text is never saved.</p>
      <button class="primary" disabled={busy} onclick={() => run(() => invoke("request_access"))}>
        Open Accessibility settings
      </button>
    {:else if status?.label === "Connecting…"}
      <p>
        Retrying the keyboard listener. If this persists, check Accessibility and reopen Unchatter.
      </p>
    {/if}
  </section>

  <KeyPicker {selected} {delays} disabled={!ready || busy} select={selectKey} />
  <form
    class="panel"
    onsubmit={(e) => {
      e.preventDefault();
      if (valid && ready && !busy && delays[selected] !== delay) save(selected, delay);
    }}
  >
    <div class="between">
      <h3><kbd>{names[selected]}</kbd> Repeat delay</h3>
      <div class="number">
        <input
          aria-label="Delay in milliseconds"
          type="number"
          min="1"
          max="250"
          required
          bind:value={delay}
          disabled={!ready || busy}
        /> ms
      </div>
    </div>
    <input
      type="range"
      min="1"
      max="250"
      aria-label="Repeat delay"
      value={delay ?? 40}
      oninput={(e) => (delay = e.currentTarget.valueAsNumber)}
      disabled={!ready || busy}
    />
    <div class="between actions">
      <p>
        {!valid
          ? "Use a whole number from 1 to 250 ms."
          : "Try 40 ms. Lower it if double letters disappear."}
      </p>
      {#if delays[selected]}
        <button type="button" disabled={busy} onclick={() => save(selected)}>Remove</button>
      {/if}
      <button class="primary" disabled={!ready || busy || !valid || delays[selected] === delay}>
        {delays[selected] ? "Update" : "Add key"}
      </button>
    </div>
  </form>
  {#if configured.length}
    <div class="chips">
      {#each configured as code (code)}
        <button disabled={busy} aria-label={"Edit " + names[code]} onclick={() => selectKey(code)}>
          {names[code]} · {delays[code]} ms
        </button>
      {/each}
    </div>
  {/if}
  <footer>
    <label class="row">
      <input
        type="checkbox"
        checked={login ?? false}
        disabled={login === undefined || busy}
        onchange={(e) => {
          const enabled = e.currentTarget.checked;
          e.currentTarget.checked = !enabled;
          void run(async () => {
            login = await invoke<boolean>("launch_at_login", { enabled });
          });
        }}
      />
      Launch at login
    </label>
    <p>Closing this window keeps Unchatter in the ⌨ menu bar menu.</p>
  </footer>
</main>
