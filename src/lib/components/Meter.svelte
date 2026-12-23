<script lang="ts">
  // Spec 020: medidor de nivel, una barra por canal (mono o estereo). Spec 034:
  // raya de pico y aviso de saturacion.
  import { meterHeight } from "../meter";
  import type { MeterReading } from "../stores/meters.svelte";

  let {
    reading,
    label,
    channels = 1,
  }: {
    /** null si no llegan niveles. */
    reading: MeterReading | null;
    label: string;
    /** Barras que se pintan mientras no llegan niveles. */
    channels?: number;
  } = $props();

  const bars = $derived(reading?.levels ?? Array<number>(channels).fill(-Infinity));
  const loudest = $derived(reading ? Math.max(...reading.levels) : null);
  const text = $derived(
    loudest === null
      ? "Sin datos"
      : `${Math.round(loudest)} dB${reading?.clipped ? ", ha saturado" : ""}`,
  );
</script>

<div
  class={["meter", { clipped: reading?.clipped }]}
  role="meter"
  aria-label={label}
  aria-valuemin={-60}
  aria-valuemax={0}
  aria-valuenow={loudest === null ? -60 : Math.round(Math.min(0, Math.max(-60, loudest)))}
  aria-valuetext={text}
>
  {#each bars as db, i (i)}
    {@const peak = meterHeight(reading?.peaks?.[i] ?? -Infinity)}
    <i>
      <b style:clip-path="inset({(1 - meterHeight(db)) * 100}% 0 0 0)"></b>
      {#if peak > 0}
        <s style:top="{(1 - peak) * 100}%"></s>
      {/if}
    </i>
  {/each}
</div>

<style>
  .meter {
    position: relative;
    display: flex;
    gap: 1px;
    height: 100%;
  }
  i {
    position: relative;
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
  s {
    position: absolute;
    left: 0;
    right: 0;
    height: 2px;
    background: var(--tx);
  }
  /* Encima del medidor, para que se vea tambien con la barra llena. */
  .clipped::before {
    content: "";
    position: absolute;
    inset: -9px -1px auto;
    height: 7px;
    border-radius: 2px;
    background: var(--ro);
  }
</style>
