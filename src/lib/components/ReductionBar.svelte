<script lang="ts">
  // Spec 035: cuanto esta bajando el gate o el compresor de una tira. Crece
  // desde arriba, con la escala de los medidores.
  import { meterHeight } from "../meter";
  import { meters, type Reducer } from "../stores/meters.svelte";

  let { id, by, label }: { id: string; by: Reducer; label: string } = $props();

  $effect(() => meters.watch("dynamics"));

  const db = $derived(meters.reduction(by, id));
  const share = $derived(db === null ? 0 : 1 - meterHeight(-db));
</script>

<div
  class={["reduction", by]}
  role="meter"
  aria-label={label}
  aria-valuemin={0}
  aria-valuemax={60}
  aria-valuenow={Math.round(Math.min(60, db ?? 0))}
  aria-valuetext={db === null ? "Sin datos" : `${Math.round(db)} dB`}
>
  <b style:clip-path="inset(0 0 {(1 - share) * 100}% 0)"></b>
</div>

<style>
  .reduction {
    width: var(--bar-w, 3px);
    height: 100%;
  }
  b {
    display: block;
    height: 100%;
    background: var(--am);
  }
  /* Ni verde ni amarillo: no es un nivel. */
  .gate b {
    background: var(--mu);
  }
</style>
