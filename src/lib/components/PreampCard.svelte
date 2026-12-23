<script lang="ts">
  // Spec 015: ganancia de preamp y 48 V de una entrada.
  import { mixer } from "../stores/mixer.svelte";
  import { settings } from "../stores/settings.svelte";
  import type { ChannelState } from "../types";

  let { channel }: { channel: ChannelState } = $props();

  let asking = $state(false);
  const gain = $derived(channel.gain ?? 0);
  const STEPS = [-6, -1, 1, 6];

  function text(db: number): string {
    return `${db > 0 ? "+" : ""}${db.toFixed(1)} dB`;
  }

  function togglePhantom(): void {
    // Dar 48 V pide confirmacion (salvo que se quite en Ajustes); quitarlos, no.
    if (channel.phantom) void mixer.setPhantom(channel.id, false);
    else if (settings.values.confirmPhantom) asking = true;
    else give();
  }

  function give(): void {
    asking = false;
    void mixer.setPhantom(channel.id, true);
  }
</script>

<div class="card preamp">
  <h2>Previo</h2>
  {#if channel.gain === null}
    <p class="muted-text">
      Este canal no usa su entrada por defecto: la ganancia y los 48 V no se tocan desde aquí.
    </p>
  {:else}
    <div class="gain">
      <label>
        Ganancia
        <input
          class="field mono"
          type="number"
          disabled={settings.values.concert}
          min="-12"
          max="60"
          step="0.5"
          value={gain}
          onchange={(e) => {
            mixer.setGain(channel.id, e.currentTarget.valueAsNumber);
            e.currentTarget.value = String(channel.gain);
          }}
        />
      </label>
      <output class="mono" aria-label="Ganancia actual">{text(gain)}</output>
    </div>
    <div class="steps" role="group" aria-label="Cambiar la ganancia">
      {#each STEPS as step (step)}
        <button
          class="mono"
          disabled={settings.values.concert}
          onclick={() => mixer.setGain(channel.id, gain + step)}
        >
          {step > 0 ? `+${step}` : step} dB
        </button>
      {/each}
    </div>

    <button
      class="phantom"
      aria-pressed={channel.phantom}
      disabled={settings.values.concert}
      onclick={togglePhantom}
    >
      48 V (phantom): {channel.phantom ? "puesto" : "quitado"}
    </button>
    {#if asking && !channel.phantom && !settings.values.concert}
      <div class="ask" role="alertdialog" aria-label="Confirmar 48 V">
        <p>¿Dar 48 V a este canal? Baja antes el volumen: puede sonar un golpe.</p>
        <div class="steps">
          <button class="danger" onclick={give}>Dar 48 V</button>
          <button onclick={() => (asking = false)}>Cancelar</button>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .preamp {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 12px;
    max-width: 420px;
  }
  .gain {
    display: flex;
    align-items: flex-end;
    gap: 16px;
  }
  label {
    display: grid;
    gap: 4px;
    width: 120px;
  }
  output {
    font-size: 24px;
  }
  .steps {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .steps button {
    min-width: 72px;
    min-height: 44px;
  }
  .phantom {
    min-height: 44px;
  }
  .phantom[aria-pressed="true"] {
    background: var(--am);
    color: var(--am-ink);
    font-weight: 600;
  }
  .ask {
    display: grid;
    gap: 10px;
    padding: 12px;
    background: var(--p3);
    border-radius: 8px;
  }
</style>
