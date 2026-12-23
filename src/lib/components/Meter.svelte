<script lang="ts">
  // Spec 020: medidor de nivel, una barra por canal (mono o estereo).
  import { meterHeight } from "../meter";

  let {
    levels,
    label,
    channels = 1,
  }: {
    /** dB de cada barra; null si no llegan. */
    levels: number[] | null;
    label: string;
    /** Barras que se pintan mientras no llegan niveles. */
    channels?: number;
  } = $props();

  const bars = $derived(levels ?? Array<number>(channels).fill(-Infinity));
  const loudest = $derived(levels ? Math.max(...levels) : null);
</script>

<div
  class="meter"
  role="meter"
  aria-label={label}
  aria-valuemin={-60}
  aria-valuemax={0}
  aria-valuenow={loudest === null ? -60 : Math.round(Math.min(0, Math.max(-60, loudest)))}
  aria-valuetext={loudest === null ? "Sin datos" : `${Math.round(loudest)} dB`}
>
  {#each bars as db, i (i)}
    <i><b style:clip-path="inset({(1 - meterHeight(db)) * 100}% 0 0 0)"></b></i>
  {/each}
</div>

<style>
  .meter {
    display: flex;
    gap: 1px;
    height: 100%;
  }
  i {
    flex: 1;
    overflow: hidden;
    border-radius: 2px;
    background: var(--pz);
  }
  b {
    display: block;
    height: 100%;
    /* Amarillo desde -12 dB: el 20 % de arriba. Lo que falta se recorta. */
    background: linear-gradient(var(--am) 20%, var(--ok) 20%);
    transition: clip-path 60ms linear;
  }
</style>
