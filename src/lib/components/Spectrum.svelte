<script lang="ts">
  // Spec 075: el espectro de una tira, dibujado detras de lo que haya en la caja
  // que lo contiene. Orientativo: se supone que las 100 bandas de la mesa van de
  // 20 Hz a 20 kHz repartidas por igual en escala logaritmica.
  import { onMount, untrack } from "svelte";
  import { mixerClient } from "../mixer-client";
  import { feedback } from "../stores/feedback.svelte";
  import { meters } from "../stores/meters.svelte";

  let { id }: { id: string } = $props();

  /** dB que queda al pie de la caja. */
  const FLOOR_DB = -80;

  // La mesa analiza una sola senal: se le pide esta al ensenarla. Mientras se
  // vigilan los acoples (spec 064) no se le quita.
  $effect(() => {
    const strip = id;
    if (feedback.on) return;
    untrack(() => void mixerClient.setAnalyzer(strip).catch(() => {}));
  });
  onMount(() => meters.watch("rta"));

  const area = $derived.by(() => {
    const other = feedback.on && feedback.channel !== id;
    const levels = other ? undefined : meters.reading("rta", "rta")?.levels;
    if (!levels || levels.length < 2) return "";
    const points = levels.map((db, i) => {
      const height = Math.min(1, Math.max(0, 1 - db / FLOOR_DB));
      return `${((i / (levels.length - 1)) * 100).toFixed(2)} ${((1 - height) * 100).toFixed(2)}`;
    });
    return `M0 100L${points.join("L")}L100 100Z`;
  });
</script>

<svg class="spectrum" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
  <path d={area} />
</svg>

<style>
  .spectrum {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  path {
    fill: var(--mu);
    opacity: 0.28;
  }
</style>
