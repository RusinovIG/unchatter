<script lang="ts">
  import { keys, names, legends, rows } from "./keys";
  let {
    selected,
    delays,
    disabled,
    select,
  }: {
    selected: number;
    delays: Record<number, number>;
    disabled: boolean;
    select: (code: number) => void;
  } = $props();
  let list = $state(false);
  let query = $state("");
  let matches = $derived(
    keys.filter((code) => names[code].toLowerCase().includes(query.trim().toLowerCase())),
  );
</script>

<div class="between">
  <h2>Key delays</h2>
  <div class="tabs">
    <button aria-pressed={!list} onclick={() => (list = false)}>Keyboard</button>
    <button aria-pressed={list} onclick={() => (list = true)}>List</button>
  </div>
</div>
{#if list}
  <div class="search">
    <input type="search" aria-label="Find a key" placeholder="Find a key…" bind:value={query} />
    <div class="matches">
      {#each matches as code (code)}
        <button {disabled} aria-pressed={selected === code} onclick={() => select(code)}>
          {names[code]}
          {#if delays[code]}
            · {delays[code]} ms{/if}
        </button>
      {:else}
        <p>No matching keys.</p>
      {/each}
    </div>
  </div>
{:else}
  <div class="board">
    {#each rows as row, index (index)}
      <div class="keyrow">
        {#each row as code, col (col)}
          {#if typeof code === "string"}
            <span aria-hidden="true" style:flex={code === "caps" ? 1.8 : 2.5}>{code}</span>
          {:else}
            <button
              class={["cap", { protected: delays[code] }]}
              style:flex={code === 49
                ? 8
                : code === 36
                  ? 2.2
                  : code === 51
                    ? 2
                    : [48, 42].includes(code)
                      ? 1.5
                      : 1}
              {disabled}
              aria-label={names[code]}
              aria-pressed={selected === code}
              title={names[code] + (delays[code] ? " · " + delays[code] + " ms" : "")}
              onclick={() => select(code)}
            >
              {legends[code] ?? names[code]}
            </button>
          {/if}
        {/each}
      </div>
    {/each}
  </div>
{/if}
<div class="legend between">
  <span>US key positions</span><span>● Protected keys ({Object.keys(delays).length})</span>
</div>
