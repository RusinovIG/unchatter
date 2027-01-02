<script lang="ts">
  import { tick } from "svelte";
  import { names } from "./keys";
  import { position, start, sample, recommend, singleTarget, pairTarget } from "./calibration";
  let {
    code,
    filtered,
    apply,
    close,
  }: { code: number; filtered: boolean; apply: (ms: number) => void; close: () => void } = $props();
  let field = $state<globalThis.HTMLInputElement>();
  let data = $state(start());
  let pairs = $state(false);
  let done = $derived(data.pairs >= pairTarget);
  let result = $derived(recommend(data));
  let hint = $state("");
  async function begin(double = false) {
    data = double ? { ...data, down: false, release: -1 } : start();
    pairs = double;
    hint = "";
    await tick();
    field?.focus();
  }
  function record(e: globalThis.KeyboardEvent) {
    if (e.metaKey || e.ctrlKey || e.altKey || e.isComposing || (e.shiftKey && e.code === "Tab"))
      return;
    if (e.code !== position(code)) {
      hint = "Use the selected key.";
      return;
    }
    e.preventDefault();
    const next = sample(data, e.timeStamp, e.type === "keydown", pairs, e.repeat);
    if (e.type === "keydown" && !e.repeat) {
      hint =
        next.repeats > data.repeats
          ? "Possible repeat · " + Math.round(e.timeStamp - data.release) + " ms"
          : "";
    }
    data = next;
  }
</script>

<section class="panel calibration" aria-label="Calibrate repeat delay">
  <div class="between">
    <h2>Calibrate {names[code]}</h2>
    <button onclick={close}>Cancel</button>
  </div>
  {#if filtered}
    <p>
      Pause filtering above before testing this key so all presses reach the test field. Resume when
      finished.
    </p>
  {:else if done}
    <p>
      {data.repeats} possible repeats · longest repeat gap {Math.ceil(data.longest)} ms · fastest deliberate
      pair {Math.floor(data.shortest)} ms
    </p>
    {#if result !== null}
      <p>Suggested delay <strong>{result} ms</strong>. Review the slider, then save the key.</p>
    {:else}
      <p>
        {data.repeats
          ? "The timings overlap or are outside the supported range."
          : "No accidental repeats detected."} Keep your current delay or try again.
      </p>
    {/if}
    <div class="between">
      <button onclick={() => begin()}>Try again</button>
      {#if result !== null}<button
          class="primary"
          onclick={() => {
            if (result !== null) apply(result);
          }}
        >
          Use {result} ms
        </button>{/if}
    </div>
  {:else}
    <p>
      {pairs
        ? "Tap twice quickly, then wait a second before the next pair."
        : "Tap once per second. Take your time so unexpected repeats stand out."}
    </p>
    <input
      readonly
      aria-label="Calibration test field"
      placeholder={"Click here and tap " + names[code]}
      bind:this={field}
      onkeydown={record}
      onkeyup={record}
      onblur={() => {
        data.down = false;
        data.release = -1;
      }}
    />
    <div class="between">
      <span role="status">
        {pairs
          ? data.pairs + " / " + pairTarget + " pairs"
          : data.singles + " / " + singleTarget + " single taps"}
        {hint}
      </span>
      {#if !pairs}<button
          disabled={data.singles < singleTarget || data.down}
          onclick={() => begin(true)}
        >
          Test double taps
        </button>{/if}
    </div>
  {/if}
</section>

<style>
  .calibration {
    margin: 12px 0;
  }
  .calibration p {
    margin: 12px 0;
  }
  .calibration input {
    width: 100%;
    margin-bottom: 12px;
    padding: 14px;
    text-align: center;
    background: var(--tray);
  }
</style>
