<script lang="ts">
  // Spec 100: el musico sube o baja lo suyo de un toque, sin saber que canales
  // son.
  import { onDestroy } from "svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { displayName } from "../strips";

  let { bus, own }: { bus: number; own: string[] } = $props();

  const NOTICE_MS = 3500;

  let busy = $state(false);
  let said = $state("");
  let timer: ReturnType<typeof setTimeout> | undefined;

  const mine = $derived(mixer.channels.filter((c) => own.includes(c.id)));
  const what = $derived(mine.length === 1 ? displayName(mine[0]) : "lo tuyo");

  async function press(up: boolean): Promise<void> {
    busy = true;
    const done = await mixer.moreOfMe(bus, own, up);
    busy = false;
    if (!done) return;
    if (!up) said = "Tú un poco más bajo y el resto un poco más alto.";
    else if (done.atCeiling) said = "Ya estás en tu tope: he bajado un poco el resto.";
    else said = "Tú un poco más alto y el resto un poco más bajo.";
    clearTimeout(timer);
    timer = setTimeout(() => (said = ""), NOTICE_MS);
  }

  onDestroy(() => clearTimeout(timer));
</script>

<div class="card">
  {#if mine.length}
    <button class="less" disabled={busy} onclick={() => press(false)}>Menos de mí</button>
    <button class="more primary" disabled={busy} onclick={() => press(true)}>Más de mí</button>
    <p class="muted-text" role="status">{said || `Sube ${what} y baja un poco el resto.`}</p>
  {:else}
    <p class="muted-text">El técnico aún no ha marcado cuál es tu canal.</p>
  {/if}
</div>

<style>
  .card {
    display: grid;
    grid-template-columns: 1fr 2fr;
    gap: 8px;
    padding: 10px;
  }
  button {
    min-height: 60px;
    font-size: 16px;
  }
  .more {
    font-size: 20px;
  }
  p {
    grid-column: 1 / -1;
  }
</style>
