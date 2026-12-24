<script lang="ts">
  // Specs 015 y 022: ganancia de preamp y 48 V de una entrada, y lo que hace la
  // tira con la senal al entrar: low-cut, trim y polaridad.
  import { onMount } from "svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";
  import type { ChannelState } from "../types";
  import InputSource from "./InputSource.svelte";
  import ParamSlider from "./ParamSlider.svelte";
  import ParamSwitch from "./ParamSwitch.svelte";
  import SpectrumPanel from "./SpectrumPanel.svelte";

  let {
    channel,
    expanded = false,
  }: { channel: ChannelState; /** Se ve sola, con sitio para el espectro. */ expanded?: boolean } =
    $props();

  const lowCut = $derived(
    params.get(channel.id, "lowcut.on")?.value
      ? (params.get(channel.id, "lowcut.freq")?.value ?? null)
      : null,
  );

  // La tarjeta se monta de nuevo con cada tira: basta con leer una vez.
  onMount(() => params.load(channel.id, "preamp"));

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
  <div class="source">
    <span aria-hidden="true">Entrada</span>
    <InputSource id={channel.id} label="Entrada" />
  </div>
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
    {#if settings.values.gainAssist}
      <p class="muted-text">GainAssist activado: la mezcla se compensa al moverla.</p>
    {/if}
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

  <div class="strip-params">
    {#if expanded && settings.values.spectrum}
      <SpectrumPanel id={channel.id} marker={lowCut} what="Low-cut" />
    {/if}
    <ParamSwitch id={channel.id} param="lowcut.on" label="Low-cut" />
    <ParamSlider
      id={channel.id}
      param="lowcut.freq"
      label="Frecuencia del low-cut"
      unit="Hz"
      disabled={!params.get(channel.id, "lowcut.on")?.value}
    />
    <ParamSwitch
      id={channel.id}
      param="polarity"
      label="Polaridad"
      on="invertida"
      off="normal"
    />
    <ParamSlider id={channel.id} param="usb.trim" label="Trim de USB" unit="+dB" home={0.5} />
    <p class="muted-text">El trim solo afecta a la señal que llega por USB.</p>
  </div>
</div>

<style>
  .preamp {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 12px;
    max-width: 420px;
  }
  .source {
    display: flex;
    align-items: center;
    gap: 12px;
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
  .strip-params {
    display: grid;
    justify-items: start;
    gap: 10px;
    width: 100%;
    padding-top: 14px;
    border-top: 1px solid var(--ln);
  }
  .strip-params > :global(.param) {
    width: 100%;
  }
  .ask {
    display: grid;
    gap: 10px;
    padding: 12px;
    background: var(--p3);
    border-radius: 8px;
  }
</style>
