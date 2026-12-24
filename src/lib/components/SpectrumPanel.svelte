<script lang="ts">
  // Spec 075: el espectro junto a un filtro, con una linea en su frecuencia.
  import { feedback } from "../stores/feedback.svelte";
  import { stripTitle } from "../strips";
  import { formatValue } from "../units";
  import Spectrum from "./Spectrum.svelte";

  let {
    id,
    marker = null,
    what,
  }: {
    id: string;
    /** Hz del filtro; `null` si esta quitado. */
    marker?: number | null;
    /** Que marca la linea. */
    what: string;
  } = $props();

  const at = $derived(marker === null ? null : Math.log10(marker / 20) / 3);
  const label = $derived(
    `Espectro de la señal del ${stripTitle(id)}` +
      (marker === null ? "" : `. ${what} en ${formatValue(marker, "Hz")}`),
  );
</script>

{#if feedback.on && feedback.channel !== id}
  <p class="muted-text">El analizador lo está usando el detector de acoples.</p>
{/if}
<div class="panel" role="img" aria-label={label}>
  <Spectrum {id} />
  {#if at !== null}
    <i style:left={`${at * 100}%`}></i>
  {/if}
  {#each [100, 1000, 10000] as hz (hz)}
    <span class="mono" style:left={`${(Math.log10(hz / 20) / 3) * 100}%`} aria-hidden="true">
      {hz >= 1000 ? `${hz / 1000}k` : hz}
    </span>
  {/each}
</div>

<style>
  .panel {
    position: relative;
    flex: none;
    width: 100%;
    height: 110px;
    overflow: hidden;
    border-radius: 7px;
    background: var(--pz);
  }
  i {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    background: var(--ac);
  }
  span {
    position: absolute;
    bottom: 2px;
    padding-left: 3px;
    color: var(--mu);
    font-size: 11px;
  }
</style>
