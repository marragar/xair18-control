<script lang="ts">
  // Spec 079: los espectros de dos canales superpuestos, con la zona donde chocan.
  import { onDestroy } from "svelte";
  import { clashes } from "../stores/clashes.svelte";
  import { feedback } from "../stores/feedback.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { displayName, stripLabel } from "../strips";
  import { formatValue } from "../units";

  /** dB que queda al pie del dibujo. */
  const FLOOR_DB = -80;
  /** Ancho de la franja que marca el choque, en tanto por uno. */
  const MARK = 0.12;

  const inputs = $derived(mixer.channels.filter((c) => c.id.startsWith("ch")));
  const result = $derived(clashes.result);

  function name(id: string): string {
    const strip = mixer.strip(id);
    return strip ? displayName(strip) : id;
  }

  function area(levels: number[]): string {
    const points = levels.map((db, i) => {
      const height = Math.min(1, Math.max(0, 1 - db / FLOOR_DB));
      return `${((i / (levels.length - 1)) * 800).toFixed(1)} ${((1 - height) * 260).toFixed(1)}`;
    });
    return `M0 260L${points.join("L")}L800 260Z`;
  }

  /** Las bandas van de 20 Hz a 20 kHz en escala logaritmica. */
  const at = $derived(
    result?.band == null ? null : result.band / (result.levels[0].length - 1),
  );

  clashes.sync();
  // Al irse de la pantalla no se sigue midiendo.
  onDestroy(() => clashes.cancel());
</script>

{#snippet choose(label: string, value: string, set: (id: string) => void)}
  <select
    class="field"
    aria-label={label}
    {value}
    disabled={clashes.measuring}
    onchange={(e) => {
      set(e.currentTarget.value);
      clashes.result = null;
      clashes.message = "";
    }}
  >
    {#each inputs as strip (strip.id)}
      <option value={strip.id}>{stripLabel(strip.id)} {displayName(strip)}</option>
    {/each}
  </select>
{/snippet}

<div class="card column">
  <h2>Choques de frecuencias</h2>
  <p>Dos instrumentos que pelean por la misma zona se tapan. Elige dos y verás dónde chocan.</p>
  <div class="pick">
    <span><i class="one"></i>{@render choose("Primer canal", clashes.a, (id) => (clashes.a = id))}</span>
    <span class="muted-text">contra</span>
    <span><i class="two"></i>{@render choose("Segundo canal", clashes.b, (id) => (clashes.b = id))}</span>
  </div>

  {#if clashes.a === clashes.b}
    <p class="warn">Elige dos canales distintos.</p>
  {:else if feedback.on}
    <p class="warn">Para el detector de acoples antes de medir: usan el mismo analizador.</p>
  {/if}

  {#if clashes.measuring}
    <p role="status">Midiendo {name(clashes.listening)}: que toque.</p>
    <button onclick={() => clashes.cancel()}>Cancelar</button>
  {:else}
    <button
      class="primary"
      disabled={clashes.a === clashes.b || feedback.on}
      onclick={() => clashes.start()}
    >
      {result ? "Medir otra vez" : "Medir"}
    </button>
    <p role="status">{clashes.message}</p>
  {/if}

  {#if result}
    <div class="graph">
      <svg
        viewBox="0 0 800 260"
        preserveAspectRatio="none"
        role="img"
        aria-label={`Espectros superpuestos de ${name(result.a)} y ${name(result.b)}`}
      >
        <path class="one" d={area(result.levels[0])} />
        <path class="two" d={area(result.levels[1])} />
      </svg>
      {#if at !== null}
        <i class="mark" style:left={`${(at - MARK / 2) * 100}%`} style:width={`${MARK * 100}%`}></i>
      {/if}
      {#each [100, 1000, 10000] as hz (hz)}
        <span class="mono" style:left={`${(Math.log10(hz / 20) / 3) * 100}%`} aria-hidden="true">
          {hz >= 1000 ? `${hz / 1000}k` : hz}
        </span>
      {/each}
    </div>
    {#if at !== null}
      <p>
        Chocan sobre todo cerca de <strong class="mono">{formatValue(20 * 1000 ** at, "Hz")}</strong>.
        Prueba a bajar esa zona en uno de los dos.
      </p>
    {:else}
      <p>Apenas se pisan: cada uno tiene su zona.</p>
    {/if}
  {/if}

  <p class="muted-text">Se mide primero un canal y luego el otro, porque la mesa solo analiza uno cada vez.</p>
</div>

<style>
  .column {
    display: grid;
    gap: 10px;
    justify-items: start;
  }
  .pick {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .pick span {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .pick select {
    width: 160px;
  }
  .pick i {
    width: 12px;
    height: 12px;
    border-radius: 3px;
  }
  i.one {
    background: var(--am);
  }
  i.two {
    background: var(--ac);
  }
  button {
    min-height: 44px;
  }
  .primary,
  .primary:hover:not(:disabled) {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  .warn {
    color: var(--am);
  }
  .graph {
    position: relative;
    width: 100%;
    height: 220px;
    overflow: hidden;
    border-radius: 7px;
    background: var(--pz);
  }
  svg {
    width: 100%;
    height: 100%;
  }
  path {
    fill-opacity: 0.45;
  }
  path.one {
    fill: var(--am);
  }
  path.two {
    fill: var(--ac);
  }
  .mark {
    position: absolute;
    top: 0;
    bottom: 0;
    background: var(--tx);
    opacity: 0.16;
  }
  .graph span {
    position: absolute;
    bottom: 2px;
    padding-left: 3px;
    color: var(--mu);
    font-size: 11px;
  }
</style>
