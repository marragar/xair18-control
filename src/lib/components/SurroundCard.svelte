<script lang="ts">
  // Spec 066: panorama 4.0 con un bus estereo delante y otro detras.
  import { onMount } from "svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { surround } from "../stores/surround.svelte";
  import { displayName, hasSends, stripLabel } from "../strips";

  const PAIRS = [1, 3, 5];

  const strips = $derived(mixer.channels.filter((c) => hasSends(c.id)));
  const state = $derived(surround.state);
  const same = $derived(surround.front === surround.rear);
  const unlinked = $derived(
    !state
      ? []
      : [
          ...(state.frontLinked ? [] : [surround.front]),
          ...(state.rearLinked ? [] : [surround.rear]),
        ],
  );
  const open = $derived(state !== null && state.front !== null);

  function side(x: number): string {
    const value = Math.round((x - 0.5) * 200);
    return value ? `${Math.abs(value)} ${value < 0 ? "izq." : "der."}` : "centro";
  }

  onMount(() => void surround.load());
</script>

{#snippet pair(label: string, value: number, choose: (odd: number) => void)}
  <label>
    {label}
    <select
      class="field"
      {value}
      onchange={(e) => {
        choose(Number(e.currentTarget.value));
        void surround.load();
      }}
    >
      {#each PAIRS as odd (odd)}
        <option value={odd}>Buses {odd}-{odd + 1}</option>
      {/each}
    </select>
  </label>
{/snippet}

<div class="card column">
  <h2>Panorama surround</h2>
  <p>Usa un bus delante y otro detrás.</p>
  <div class="choices">
    <label>
      Canal
      <select class="field" bind:value={surround.channel} onchange={() => surround.load()}>
        {#each strips as strip (strip.id)}
          <option value={strip.id}>{stripLabel(strip.id)} {displayName(strip)}</option>
        {/each}
      </select>
    </label>
    {@render pair("Delante", surround.front, (odd) => (surround.front = odd))}
    {@render pair("Detrás", surround.rear, (odd) => (surround.rear = odd))}
  </div>

  {#if same}
    <p class="warn">Delante y detrás tienen que ser buses distintos.</p>
  {:else if unlinked.length}
    <p class="warn">Para tener izquierda y derecha, los dos buses de cada pareja van enlazados.</p>
    {#each unlinked as odd (odd)}
      <button onclick={() => surround.link(odd)}>Enlazar los buses {odd}-{odd + 1}</button>
    {/each}
  {:else if state}
    {#if !open}
      <p class="warn">
        Este canal no manda nada a esos buses. Sube primero su envío y vuelve aquí.
      </p>
      <button onclick={() => surround.load()}>Volver a mirar</button>
    {/if}
    <label class="axis">
      <span>Izquierda / derecha <b class="mono">{side(state.x)}</b></span>
      <input
        type="range"
        min="0"
        max="1"
        step="0.01"
        value={state.x}
        disabled={!open}
        aria-label="Izquierda / derecha"
        aria-valuetext={side(state.x)}
        oninput={(e) => surround.move(e.currentTarget.valueAsNumber, state.front ?? 0)}
      />
    </label>
    <label class="axis">
      <span>
        Detrás / delante
        <b class="mono">{open ? `${Math.round((state.front ?? 0) * 100)} % delante` : "—"}</b>
      </span>
      <input
        type="range"
        min="0"
        max="1"
        step="0.01"
        value={state.front ?? 0.5}
        disabled={!open}
        aria-label="Detrás / delante"
        aria-valuetext={`${Math.round((state.front ?? 0) * 100)} % delante`}
        oninput={(e) => surround.move(state.x, e.currentTarget.valueAsNumber)}
      />
    </label>
    <p class="muted-text">
      Delante, los buses {surround.front}-{surround.front + 1}; detrás, los
      {surround.rear}-{surround.rear + 1}. Saca cada pareja por dos salidas en «Routing».
    </p>
  {/if}
</div>

<style>
  .column {
    display: grid;
    gap: 10px;
    justify-items: start;
  }
  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
  label {
    display: grid;
    gap: 4px;
  }
  .axis {
    width: 100%;
  }
  .axis span {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  input {
    width: 100%;
    min-height: 44px;
  }
  button {
    min-height: 44px;
  }
  .warn {
    color: var(--am);
  }
</style>
