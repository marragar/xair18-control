<script lang="ts">
  // Spec 023: nivel de una tira en los ultimos segundos, con el umbral encima.
  // Spec 035: y, desde arriba, lo que baja el gate o el compresor.
  import { untrack } from "svelte";
  import { meterHeight } from "../meter";
  import { meters, type Reducer } from "../stores/meters.svelte";

  let {
    strip,
    threshold,
    id,
    by,
    label,
  }: {
    /** Tira cuyo nivel se ensena. */
    strip: string;
    /** dB. */
    threshold: number | undefined;
    /** Tira que baja, y que la baja. Puede escuchar a otra (`strip`). */
    id: string;
    by: Reducer;
    label: string;
  } = $props();

  const SECONDS = 5;
  const MARKS = [-12, -24, -36, -48];

  $effect(() => meters.watch("strips"));
  $effect(() => meters.watch("dynamics"));

  const reduction = $derived(meters.reduction(by, id));

  type Sample = { at: number; level: number; reduction: number };
  let samples = $state.raw<Sample[]>([]);
  /** Lo mismo que `samples`, para leerlo sin que el efecto dependa de ello. */
  let kept: Sample[] = [];
  let current = "";

  $effect(() => {
    const reading = meters.reading("strips", strip);
    const at = performance.now();
    // Al escuchar otra tira se empieza de cero.
    if (current !== strip) kept = [];
    current = strip;
    if (!reading) return;
    kept = kept.filter((s) => at - s.at < SECONDS * 1000);
    kept.push({ at, level: Math.max(...reading.levels), reduction: untrack(() => reduction) ?? 0 });
    samples = [...kept];
  });

  /**
   * Relleno desde un borde (0 arriba, 100 abajo) hasta la altura de cada
   * muestra; la ultima queda a la derecha.
   */
  function area(from: number, height: (s: Sample) => number): string {
    const last = samples.at(-1);
    if (!last) return "";
    const x = (at: number): string => (100 - ((last.at - at) / (SECONDS * 1000)) * 100).toFixed(2);
    const line = samples.map((s) => `${x(s.at)},${((1 - height(s)) * 100).toFixed(1)}`);
    return `${x(samples[0].at)},${from} ${line.join(" ")} 100,${from}`;
  }
</script>

<div class="history" role="img" aria-label={label}>
  <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    {#each MARKS as mark (mark)}
      <line class="mark" x1="0" x2="100" y1={(1 - meterHeight(mark)) * 100} y2={(1 - meterHeight(mark)) * 100} />
    {/each}
    <polygon points={area(100, (s) => meterHeight(s.level))} />
    <polygon class="reduction" points={area(0, (s) => meterHeight(-s.reduction))} />
    {#if threshold !== undefined}
      <line
        class="threshold"
        x1="0"
        x2="100"
        y1={(1 - meterHeight(threshold)) * 100}
        y2={(1 - meterHeight(threshold)) * 100}
      />
    {/if}
  </svg>
  {#each MARKS as mark (mark)}
    <span class="mono" style:top="{(1 - meterHeight(mark)) * 100}%" aria-hidden="true">{mark}</span>
  {/each}
  {#if reduction !== null}
    <output class="mono">Baja {reduction.toFixed(1)} dB</output>
  {/if}
</div>

<style>
  .history {
    position: relative;
    height: 130px;
    overflow: hidden;
    border-radius: 7px;
    background: var(--pz);
  }
  svg {
    display: block;
    width: 100%;
    height: 100%;
  }
  polygon {
    fill: var(--ok);
    opacity: 0.55;
  }
  .reduction {
    fill: var(--am);
    opacity: 0.75;
  }
  output {
    position: absolute;
    right: 6px;
    bottom: 4px;
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--p);
    font-size: 12px;
  }
  line {
    vector-effect: non-scaling-stroke;
  }
  .mark {
    stroke: var(--ln);
  }
  .threshold {
    stroke: var(--am);
    stroke-width: 2;
  }
  span {
    position: absolute;
    left: 5px;
    transform: translateY(-50%);
    color: var(--mu);
    font-size: 10px;
  }
</style>
