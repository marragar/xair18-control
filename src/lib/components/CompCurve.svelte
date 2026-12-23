<script lang="ts">
  // Spec 024: curva del compresor, de -60 a 0 dB en los dos ejes, y el nivel que
  // llega marcado encima.
  import { compressorOutput, type Compressor } from "../dynamics";
  import { meterHeight } from "../meter";
  import { meters } from "../stores/meters.svelte";

  let { comp, strip }: { comp: Compressor; /** La tira que escucha. */ strip: string } = $props();

  $effect(() => meters.watch("strips"));

  /** De dB a la rejilla de 100 x 100. */
  function point(input: number): { x: number; y: number } {
    const output = compressorOutput(input, comp);
    return { x: meterHeight(input) * 100, y: (1 - meterHeight(output)) * 100 };
  }

  const curve = $derived(
    Array.from({ length: 61 }, (_, i) => point(i - 60))
      .map(({ x, y }) => `${x.toFixed(1)},${y.toFixed(1)}`)
      .join(" "),
  );
  const reading = $derived(meters.reading("strips", strip));
  const now = $derived(reading ? point(Math.max(-60, ...reading.levels)) : null);
  const threshold = $derived(meterHeight(comp.threshold) * 100);
</script>

<div class="curve" role="img" aria-label="Curva: lo que sale según lo que entra">
  <svg viewBox="0 0 100 100" aria-hidden="true">
    {#each [20, 40, 60, 80] as at (at)}
      <path class="grid" d="M{at} 0V100M0 {at}H100" />
    {/each}
    <path class="unity" d="M0 100 100 0" />
    <path class="threshold" d="M{threshold} 0V100" />
    <polyline points={curve} />
    {#if now}
      <circle cx={now.x} cy={now.y} r="2.6" />
    {/if}
  </svg>
</div>

<style>
  .curve {
    flex: none;
    width: 160px;
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: 7px;
    background: var(--pz);
  }
  svg {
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
  .unity {
    stroke: var(--mu);
    stroke-dasharray: 3 4;
  }
  .threshold {
    stroke: var(--am);
  }
  polyline {
    stroke: var(--ac);
    stroke-width: 2.5;
  }
  circle {
    fill: var(--tx);
  }
</style>
