<script lang="ts">
  import { onMount } from "svelte";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import { keys, names } from "./keys";
  import "./app.css";
  import Calibration from "./Calibration.svelte";
  import KeyPicker from "./KeyPicker.svelte";

  type Settings = { delays: Record<number, number> };
  type Status = {
    label: string;
    allowed: boolean;
    updates?: {
      current: string;
      enabled: boolean;
      automatic: boolean;
      busy: boolean;
      message: string;
      available: string | null;
    };
    blocked: number;
    stats?: Record<number, { presses: number; blocked: number }> | null;
    paused: boolean;
    remaining?: number | null;
  };

  const desktop = isTauri();
  let status = $state<Status>();
  let updates = $derived(status?.updates);
  let delays = $state<Settings["delays"]>({});
  let calibrating = $state(false);
  let selected = $state(49);
  let delay = $state<number | undefined>(40);
  let minutes = $state<number | null>(null);
  let login = $state<boolean>();
  let ready = $state(!desktop);
  let busy = $state(false);
  let error = $state("");
  let connectionError = $state("");
  let configured = $derived(keys.filter((code) => delays[code] !== undefined));

  const rows = $derived(
    configured.map((code) => ({
      code,
      count: status?.stats?.[code] ?? { presses: 0, blocked: 0 },
    })),
  );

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
    calibrating = false;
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
    <img src="/unchatter.svg" width="42" height="42" alt="" />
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
        <div class="row">
          {#if !status.paused}
            <select
              aria-label="Pause duration"
              bind:value={minutes}
              disabled={busy || !configured.length}
            >
              <option value={null}>Until resumed</option>
              {#each [5, 15, 60] as m (m)}<option value={m}>{m} min</option>{/each}
            </select>
          {:else if status.remaining}
            <span>
              {Math.floor(status.remaining / 60)}:{String(status.remaining % 60).padStart(2, "0")} left
            </span>
          {/if}
          <button
            disabled={busy || (!configured.length && !status.paused)}
            onclick={() =>
              run(() => invoke("set_pause", { minutes: status?.paused ? 0 : minutes }))}
          >
            {status.paused ? "Resume" : "Pause"}
          </button>
        </div>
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
  {#if calibrating}
    {#key status?.paused}
      <Calibration
        code={selected}
        filtered={desktop && !!delays[selected] && !status?.paused}
        apply={(ms) => {
          delay = ms;
          calibrating = false;
        }}
        close={() => (calibrating = false)}
      />
    {/key}
  {/if}
  <form
    class="panel"
    onsubmit={(e) => {
      e.preventDefault();
      if (valid && ready && !busy && delays[selected] !== delay) save(selected, delay);
    }}
  >
    <div class="between">
      <h3><kbd>{names[selected]}</kbd> Repeat delay</h3>
      <button
        type="button"
        disabled={!ready || busy}
        aria-expanded={calibrating}
        onclick={() => (calibrating = !calibrating)}
      >
        Calibrate
      </button>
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
  {#if status}
    <details class="panel statistics">
      <summary>Key statistics</summary>
      <p>
        Count presses for configured keys until you quit. Shortcuts and held repeats are excluded.
        Turning this off clears the breakdown.
      </p>
      <div class="between">
        <label class="row">
          <input
            type="checkbox"
            checked={!!status.stats}
            disabled={busy}
            onchange={(e) => {
              const enabled = e.currentTarget.checked;
              e.currentTarget.checked = !enabled;
              void run(() => invoke("collect_stats", { enabled }));
            }}
          />Track this session
        </label>
        {#if status.stats}
          <button
            disabled={busy}
            onclick={() => run(() => invoke("collect_stats", { enabled: true }))}
          >
            Reset statistics
          </button>
        {/if}
      </div>
      {#if status.stats}
        {#if configured.length}
          <table>
            <thead><tr><th>Key</th><th>Presses</th><th>Blocked</th><th>Block rate</th></tr></thead>
            <tbody>
              {#each rows as { code, count } (code)}
                <tr>
                  <th scope="row">{names[code]}</th><td>{count.presses}</td><td>
                    {count.blocked}
                  </td><td>
                    {count.presses ? ((100 * count.blocked) / count.presses).toFixed(1) + "%" : "—"}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        {:else}<p>Add a key to start counting.</p>{/if}
        <p>The session total above includes blocks before tracking or reset.</p>
      {/if}
    </details>
  {/if}
  {#if updates}
    <section class="panel updates" aria-label="Software updates">
      <div class="between">
        <h3>Unchatter {updates.current}</h3>
        {#if updates.enabled}
          <button
            disabled={busy || updates.busy}
            onclick={() => run(() => invoke("check_updates"))}
          >
            Check for updates
          </button>
        {/if}
      </div>
      {#if updates.enabled}
        <label class="row">
          <input
            type="checkbox"
            checked={updates.automatic}
            disabled={busy || updates.busy}
            onchange={(e) => {
              const enabled = e.currentTarget.checked;
              e.currentTarget.checked = !enabled;
              void run(() => invoke("automatic_updates", { enabled }));
            }}
          />Check automatically at launch and daily
        </label>
        {#if updates.message}<p role="status">{updates.message}</p>{/if}
        {#if updates.available}
          <div class="between">
            <strong>Version {updates.available} available</strong>
            <button
              class="primary"
              disabled={busy || updates.busy}
              onclick={() => {
                const version = updates?.available;
                if (version) void run(() => invoke("install_update", { version }));
              }}
            >
              Install and restart
            </button>
          </div>
        {/if}
      {:else}
        <p>In-app updates are unavailable in this build.</p>
      {/if}
    </section>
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
    <p>Reopen settings from the keyboard icon in the menu bar.</p>
  </footer>
</main>
