<script lang="ts">
  // Spec 025: curva del EQ con una bola por banda para arrastrarla.
  import { eqDb, isCut, type EqBand } from "../eq";
  import { history } from "../stores/history.svelte";
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";
  import { stripTitle } from "../strips";
  import { formatValue } from "../units";
  import Spectrum from "./Spectrum.svelte";

  let {
    id,
    bands,
    selected,
    on,
    onselect,
  }: {
    id: string;
    bands: EqBand[];
    /** Indice de la banda elegida. */
    selected: number;
    on: boolean;
    onselect: (band: number) => void;
  } = $props();

  const LOW = 20;
  const DECADES = 3;
  /** Lo que se ve por arriba y por abajo; las bandas llegan a 15. */
  const RANGE_DB = 18;
  const POINTS = 160;
  const LINES_HZ = [50, 100, 200, 500, 1000, 2000, 5000, 10000];
  const LINES_DB = [-12, -6, 0, 6, 12];

  let plot: HTMLElement;
  /** Banda que se arrastra y donde se cogio respecto a su centro. */
  let drag: { pointer: number; band: number; dx: number; dy: number } | null = null;

  const x = (hz: number) => Math.log10(hz / LOW) / DECADES;
  const y = (db: number) => 0.5 - db / RANGE_DB / 2;

  const line = $derived(
    Array.from({ length: POINTS + 1 }, (_, i) => {
      const db = eqDb(bands, LOW * 10 ** ((i / POINTS) * DECADES));
      // Un corte se va muy abajo: basta con que salga de la vista.
      const shown = Math.min(2 * RANGE_DB, Math.max(-2 * RANGE_DB, db));
      return `${((i / POINTS) * 100).toFixed(2)},${(y(shown) * 100).toFixed(2)}`;
    }).join(" "),
  );

  const name = (band: number, param: "freq" | "gain") => `eq.${band + 1}.${param}`;
  const height = (band: EqBand) => y(isCut(band.type) ? 0 : band.gain);
  const clamp = (value: number) => Math.min(1, Math.max(0, value));

  function hold(band: number, active: boolean): void {
    params.drag(id, name(band, "freq"), active);
    params.drag(id, name(band, "gain"), active);
  }

  function start(e: PointerEvent, band: number): void {
    if (e.button !== 0 || drag) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    const box = plot.getBoundingClientRect();
    drag = {
      pointer: e.pointerId,
      band,
      dx: e.clientX - box.left - x(bands[band].freq) * box.width,
      dy: e.clientY - box.top - height(bands[band]) * box.height,
    };
    hold(band, true);
    onselect(band);
  }

  function move(e: PointerEvent): void {
    // Con dos dedos solo manda el primero.
    if (drag?.pointer !== e.pointerId) return;
    const box = plot.getBoundingClientRect();
    const { band, dx, dy } = drag;
    const db = (0.5 - (e.clientY - box.top - dy) / box.height) * 2 * RANGE_DB;
    // Frecuencia y ganancia se deshacen juntas.
    history.group(`ball:${id}:${band}`, `banda ${band + 1} del EQ del ${stripTitle(id)}`, () => {
      params.setPosition(id, name(band, "freq"), clamp((e.clientX - box.left - dx) / box.width));
      if (!isCut(bands[band].type)) {
        params.setPosition(id, name(band, "gain"), clamp((db + 15) / 30));
      }
    });
  }

  function end(): void {
    if (!drag) return;
    hold(drag.band, false);
    drag = null;
  }

  function key(e: KeyboardEvent, band: number): void {
    const freq = params.get(id, name(band, "freq"));
    const gain = params.get(id, name(band, "gain"));
    if (!freq || !gain) return;
    const across = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    const up = { ArrowDown: -1, ArrowUp: 1 }[e.key];
    if (across) {
      const by = across * (e.shiftKey ? 0.05 : 0.005);
      params.setPosition(id, name(band, "freq"), clamp(freq.position + by));
    } else if (up && !isCut(bands[band].type)) {
      params.set(id, name(band, "gain"), gain.value + up * (e.shiftKey ? 1 : 0.25));
    } else if (!up) {
      return;
    }
    e.preventDefault();
  }

  function describe(band: EqBand, index: number): string {
    const gain = isCut(band.type) ? "" : `, ${formatValue(band.gain, "+dB")}`;
    return `Banda ${index + 1}: ${formatValue(band.freq, "Hz")}${gain}`;
  }

  function release(e: PointerEvent): void {
    if (drag?.pointer === e.pointerId) end();
  }

  // Si la tarjeta se cierra a medio arrastrar, el control no se queda cogido.
  $effect(() => end);
</script>

<div class={["curve", { off: !on }]} bind:this={plot}>
  {#if settings.values.spectrum}
    <Spectrum {id} />
  {/if}
  <svg class="lines" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    {#each LINES_HZ as hz (hz)}
      <path class="grid" d="M{x(hz) * 100} 0V100" />
    {/each}
    {#each LINES_DB as db (db)}
      <path class={["grid", { zero: db === 0 }]} d="M0 {y(db) * 100}H100" />
    {/each}
    <polyline points={line} />
  </svg>
  {#each [100, 1000, 10000] as hz (hz)}
    <span class="hz mono" style:left={`${x(hz) * 100}%`}>{hz >= 1000 ? `${hz / 1000}k` : hz}</span>
  {/each}
  {#each [-12, 12] as db (db)}
    <span class="db mono" style:top={`${y(db) * 100}%`}>{db > 0 ? `+${db}` : db}</span>
  {/each}
  {#each bands as band, index (index)}
    <button
      class={["ball", { selected: index === selected }]}
      style:left={`${x(band.freq) * 100}%`}
      style:top={`${height(band) * 100}%`}
      aria-label={describe(band, index)}
      aria-pressed={index === selected}
      disabled={settings.values.concert}
      onpointerdown={(e) => start(e, index)}
      onpointermove={move}
      onpointerup={release}
      onpointercancel={release}
      onlostpointercapture={release}
      onfocus={() => onselect(index)}
      onkeydown={(e) => key(e, index)}
    >
      <span>{index + 1}</span>
    </button>
  {/each}
</div>

<style>
  .curve {
    position: relative;
    height: clamp(170px, 36vh, 340px);
    overflow: hidden;
    border-radius: 7px;
    background: var(--pz);
  }
  .lines {
    /* Por encima del espectro. */
    position: relative;
    display: block;
    width: 100%;
    height: 100%;
  }
  path,
  polyline {
    fill: none;
    vector-effect: non-scaling-stroke;
  }
  .grid {
    stroke: var(--ln);
  }
  .zero {
    stroke: var(--mu);
  }
  polyline {
    stroke: var(--ac);
    stroke-width: 2.5;
  }
  .off polyline {
    stroke: var(--mu);
  }
  .hz,
  .db {
    position: absolute;
    color: var(--mu);
    font-size: 11px;
    pointer-events: none;
  }
  .hz {
    bottom: 2px;
    padding-left: 3px;
  }
  .db {
    left: 4px;
    transform: translateY(-100%);
  }
  /* El boton es grande para el dedo; la bola que se ve, no. */
  .ball,
  .ball:hover:not(:disabled) {
    position: absolute;
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    min-height: 0;
    margin: -22px 0 0 -22px;
    padding: 0;
    border: 0;
    background: none;
    touch-action: none;
    cursor: grab;
  }
  .ball span {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: 2px solid var(--ac);
    border-radius: 50%;
    background: var(--p);
    color: var(--tx);
    font-size: 12px;
    font-weight: 700;
  }
  .ball.selected {
    z-index: 1;
  }
  .ball.selected span {
    background: var(--tx);
    color: var(--p);
  }
</style>
