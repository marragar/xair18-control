<script lang="ts">
  import { onDestroy } from "svelte";
  import { formatDb } from "../fader";
  import { mixer } from "../stores/mixer.svelte";
  import type { ChannelState } from "../types";

  let { channel }: { channel: ChannelState } = $props();

  // Escala en dB (spec 069). El mando recorre el valor OSC de forma lineal, asi
  // que cada marca es una posicion fija de la curva ya verificada
  // (docs/knowledge/protocol/fader-curve.md): top = 1 - valor.
  const MARKS = [
    { top: 0, label: "10" },
    { top: 12.5, label: "5" },
    { top: 25, label: "0" },
    { top: 37.5, label: "5" },
    { top: 50, label: "10" },
    { top: 62.5, label: "20" },
    { top: 75, label: "30" },
    { top: 93.75, label: "60" },
  ];

  // Si se cambia de seccion en pleno arrastre no llega el pointerup, y los
  // eventos de la mesa quedarian ignorados para este canal.
  onDestroy(() => mixer.endDrag(channel.channel));
</script>

<div class="strip" class:muted={channel.muted}>
  <span class="label mono">{String(channel.channel).padStart(2, "0")}</span>

  <div class="fader">
    <div class="scale mono" aria-hidden="true">
      {#each MARKS as mark (mark.top)}
        <span style:top="{mark.top}%">{mark.label}</span>
      {/each}
    </div>
    <div class="track" aria-hidden="true"></div>
    <input
      type="range"
      min="0"
      max="1"
      step="0.001"
      value={channel.fader}
      aria-label={`Fader canal ${channel.channel}`}
      aria-valuetext={`${formatDb(channel.db)} dB`}
      oninput={(e) => mixer.setFader(channel.channel, e.currentTarget.valueAsNumber)}
      onpointerdown={() => mixer.beginDrag(channel.channel)}
      onpointerup={() => mixer.endDrag(channel.channel)}
      onpointercancel={() => mixer.endDrag(channel.channel)}
    />
    <!-- El mando que se ve. WebKitGTK pinta descolocado el del propio input, asi
         que el input queda invisible y solo atiende raton, dedo y teclado. -->
    <div class="cap" style:--value={channel.fader} aria-hidden="true"></div>
  </div>

  <span class="db mono">{formatDb(channel.db)}</span>

  <button
    class="mute"
    aria-label={`Mute canal ${channel.channel}`}
    aria-pressed={channel.muted}
    onclick={() => mixer.toggleMute(channel.channel)}
  >
    Mute
  </button>
</div>

<style>
  .strip {
    flex: 1 0 68px;
    max-width: 120px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 0 5px 8px;
    background: var(--p);
    border-radius: 8px;
    overflow: hidden;
    min-height: 0;
  }
  .label {
    display: grid;
    place-items: center;
    min-height: 48px;
    margin: 0 -5px;
    background: var(--p2);
    font-weight: 600;
  }
  .muted .label {
    opacity: 0.62;
  }
  .fader {
    position: relative;
    flex: 1;
    min-height: 130px;
  }
  /* El centro del mando (32 px de alto) se mueve entre 16 px y alto - 16 px. */
  .scale,
  .track {
    position: absolute;
    top: 16px;
    bottom: 16px;
  }
  .scale {
    left: 0;
    right: 0;
    font-size: 11px;
    color: var(--mu);
  }
  .scale span {
    position: absolute;
    left: 0;
    transform: translateY(-50%);
  }
  .track {
    left: 50%;
    width: 6px;
    margin-left: -3px;
    border-radius: 3px;
    background: var(--pz);
  }
  input[type="range"] {
    position: absolute;
    top: 0;
    left: 50%;
    width: 36px;
    height: 100%;
    margin: 0 0 0 -18px;
    padding: 0;
    appearance: none;
    opacity: 0;
    writing-mode: vertical-lr;
    direction: rtl;
    /* Deslizar en horizontal sobre el fader sigue moviendo las tiras. */
    touch-action: pan-x;
    cursor: pointer;
  }
  /* El alto del mando invisible tiene que ser el del visible: de el depende que
     valor toma un clic. */
  input[type="range"]::-webkit-slider-thumb {
    appearance: none;
    width: 36px;
    height: 32px;
  }
  input[type="range"]::-moz-range-thumb {
    width: 36px;
    height: 32px;
    border: 0;
  }
  .cap {
    position: absolute;
    top: calc((100% - 32px) * (1 - var(--value)));
    left: 50%;
    width: 36px;
    height: 32px;
    margin-left: -18px;
    border-radius: 5px;
    background: linear-gradient(var(--cap) 46%, var(--pz) 46%, var(--pz) 54%, var(--cap) 54%);
    box-shadow: 0 2px 5px #000a;
    pointer-events: none;
  }
  input:focus-visible + .cap {
    outline: 2px solid var(--ac);
    outline-offset: 2px;
  }
  .db {
    text-align: center;
    font-size: 14px;
    min-height: 1.35em;
  }
  .mute {
    width: 100%;
    min-height: 40px;
    padding: 0;
    font-weight: 600;
  }
  .muted .mute {
    background: var(--ro);
    color: var(--on-ro);
  }

  @media (max-width: 699.98px) {
    .strip {
      flex: 0 0 78px;
    }
    .mute {
      min-height: 44px;
    }
  }
</style>
