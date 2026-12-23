<script lang="ts">
  // Spec 023: nivel de una tira en los ultimos segundos, con el umbral encima.
  import { meterHeight } from "../meter";
  import { meters } from "../stores/meters.svelte";

  let {
    strip,
    threshold,
    label,
  }: {
    /** Tira cuyo nivel se ensena. */
    strip: string;
    /** dB. */
    threshold: number | undefined;
    label: string;
  } = $props();

  const SECONDS = 5;
  const MARKS = [-12, -24, -36, -48];

  $effect(() => meters.watch("strips"));

  type Sample = { at: number; level: number };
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
    kept.push({ at, level: Math.max(...reading.levels) });
    samples = [...kept];
  });

  /** Relleno desde abajo; la ultima muestra queda a la derecha. */
  const area = $derived.by(() => {
    const last = samples.at(-1);
    if (!last) return "";
    const x = (at: number): string => (100 - ((last.at - at) / (SECONDS * 1000)) * 100).toFixed(2);
    const line = samples.map((s) => `${x(s.at)},${((1 - meterHeight(s.level)) * 100).toFixed(1)}`);
    return `${x(samples[0].at)},100 ${line.join(" ")} 100,100`;
  });
</script>

<div class="history" role="img" aria-label={label}>
  <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    {#each MARKS as mark (mark)}
      <line class="mark" x1="0" x2="100" y1={(1 - meterHeight(mark)) * 100} y2={(1 - meterHeight(mark)) * 100} />
    {/each}
    <polygon points={area} />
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
