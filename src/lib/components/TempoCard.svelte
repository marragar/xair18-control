<script lang="ts">
  // Spec 082: marcar el pulso y poner un delay a ese tempo.
  import { untrack } from "svelte";
  import { describeEffect } from "../effect-params";
  import { EFFECTS } from "../effects";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { FX_NUMBERS } from "../strips";
  import { FIGURES, figureMs, tapTempo } from "../tempo";

  let taps: number[] = [];
  let done = $state("");

  /** Los procesadores cargados con un efecto que tiene un tiempo que ajustar. */
  const delays = $derived(
    FX_NUMBERS.flatMap((fx) => {
      const effect = mixer.effects[fx];
      if (effect === undefined) return [];
      const params = describeEffect(effect) ?? [];
      const at = params.findIndex((p) => p.kind !== "list" && p.tempo);
      const spec = params[at];
      if (!spec || spec.kind === "list") return [];
      return [{ fx, name: EFFECTS[effect].name, param: at + 1, min: spec.min, max: spec.max }];
    }),
  );
  const target = $derived(delays.find((d) => d.fx === nav.processor) ?? delays[0]);
  const beats = $derived(FIGURES.find((f) => f.name === nav.figure)?.beats ?? 1);
  const ms = $derived(Math.round(figureMs(nav.bpm, beats)));
  let read = $state(false);

  untrack(() => void mixer.loadEffects().then(() => (read = true)));

  function tap(event: MouseEvent): void {
    const next = tapTempo(taps, event.timeStamp);
    taps = next.taps;
    if (next.bpm !== null) nav.bpm = next.bpm;
    done = "";
  }

  async function apply(): Promise<void> {
    if (!target) return;
    const { fx, param, min, max } = target;
    const time = Math.max(min, Math.min(max, ms));
    if (await mixer.setDelayTime(fx, param, (time - min) / (max - min))) {
      done = `Delay de FX ${fx} a ${time} ms.`;
    }
  }
</script>

<div class="card tempo">
  <h2>Tempo para el delay</h2>
  <div class="beat">
    <button class="primary tap" onclick={tap}>Marca aquí</button>
    <p>
      <span class="mono bpm">{Math.round(nav.bpm)}</span>
      <span class="muted-text">pulsos por minuto</span>
    </p>
  </div>
  <div class="segmented" role="group" aria-label="Figura">
    {#each FIGURES as figure (figure.name)}
      <button
        aria-pressed={nav.figure === figure.name}
        onclick={() => ((nav.figure = figure.name), (done = ""))}
      >
        {figure.name}
      </button>
    {/each}
  </div>
  {#if delays.length > 1}
    <div class="segmented" role="group" aria-label="Procesador">
      {#each delays as delay (delay.fx)}
        <button
          aria-pressed={target?.fx === delay.fx}
          onclick={() => ((nav.processor = delay.fx), (done = ""))}
        >
          FX {delay.fx} · {delay.name}
        </button>
      {/each}
    </div>
  {/if}
  {#if target}
    <button onclick={apply}>Poner el delay de FX {target.fx} a {ms} ms</button>
    <p class="muted-text">Las figuras que tenga puestas el efecto se aplican sobre este tiempo.</p>
  {:else if read}
    <p class="muted-text">No hay ningún delay cargado en los efectos.</p>
    <button onclick={() => nav.go("effects")}>Ir a Efectos</button>
  {:else}
    <p class="muted-text">Leyendo…</p>
  {/if}
  <p role="status">{done}</p>
</div>

<style>
  .tempo {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 12px;
  }
  .beat {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 20px;
  }
  .tap {
    width: 150px;
    height: 150px;
    border-radius: 50%;
    font-size: 20px;
    font-weight: 600;
    /* Que dos toques seguidos no amplien la pantalla en el movil. */
    touch-action: manipulation;
    user-select: none;
  }
  .bpm {
    display: block;
    font-size: 52px;
  }
  .segmented {
    flex-wrap: wrap;
    max-width: 100%;
  }
  p[role="status"]:empty {
    display: none;
  }
</style>
