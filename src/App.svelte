<script lang="ts">
  import { onMount } from "svelte";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import { keys, names } from "./keys";
  import "./app.css";

  type Settings = { delays: Record<number, number> };
  type Status = { label: string; allowed: boolean; blocked: number; paused: boolean };

  const desktop = isTauri();
  let status = $state<Status>();
  let delays = $state<Settings["delays"]>({});
  let selected = $state(49);
  let delay = $state<number | undefined>(40);
  let login = $state<boolean>();
  let ready = $state(false);
  let busy = $state(false);
  let error = $state("");
  let connectionError = $state("");
  let configured = $derived(keys.filter((code) => delays[code] !== undefined));

  async function refresh() {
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

  function save(code: number, ms?: number) {
    const next = { ...delays };
    if (ms === undefined) delete next[code];
    else next[code] = ms;
    void run(async () => {
      await invoke("save_settings", { settings: { delays: next } });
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
    <span class="count">{status?.blocked ?? 0} blocked this session</span>
  </header>

  {#if error || connectionError}
    <p role="alert">{error || connectionError}</p>
  {/if}

  <section class="panel">
    <div class="row">
      <strong class={["status", { active: status?.label === "Active" }]}>
        {desktop
          ? (status?.label ?? "Connecting…")
          : "Browser preview · open the desktop app to configure"}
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
      <div class="access">
        <p>
          Allow Accessibility access so Unchatter can block duplicate presses. Typed text is never
          saved.
        </p>
        <button class="primary" disabled={busy} onclick={() => run(() => invoke("request_access"))}>
          Open Accessibility settings
        </button>
      </div>
    {:else if status?.label === "Connecting…"}
      <p>
        Retrying the keyboard listener. If this persists, check Accessibility and reopen Unchatter.
      </p>
    {/if}
  </section>

  <h2>Key delays</h2>
  <p>
    Choose a physical key using US labels. Start at 40 ms and lower the delay if intentional repeats
    disappear.
  </p>
  <section class="panel">
    <form
      onsubmit={(e) => {
        e.preventDefault();
        if (delay !== undefined) save(selected, delay);
      }}
    >
      <label>
        Key
        <select
          value={selected}
          onchange={(e) => selectKey(Number(e.currentTarget.value))}
          disabled={!ready || busy}
        >
          {#each keys as code (code)}
            <option value={code}>{names[code]}</option>
          {/each}
        </select>
      </label>
      <label>
        Delay (ms)
        <input
          type="number"
          min="1"
          max="250"
          step="1"
          required
          bind:value={delay}
          disabled={!ready || busy}
        />
      </label>
      <button class="primary" disabled={!ready || busy || delays[selected] === delay}>
        {delays[selected] ? "Update" : "Add key"}
      </button>
    </form>
    {#each configured as code (code)}
      <div class="row key">
        <kbd>{names[code]}</kbd>
        <span>{delays[code]} ms</span>
        <button disabled={busy} aria-label={"Edit " + names[code]} onclick={() => selectKey(code)}>
          Edit
        </button>
        <button disabled={busy} aria-label={"Remove " + names[code]} onclick={() => save(code)}>
          Remove
        </button>
      </div>
    {:else}
      <p class="empty">Add a key to start filtering. All other keys pass through.</p>
    {/each}
  </section>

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
