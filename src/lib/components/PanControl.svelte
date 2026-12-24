<script lang="ts">
  // Spec 013: paneo de una tira. L / valor / R y doble clic para centrar.
  import { onDestroy } from "svelte";
  import { panDescription, panText } from "../pan";
  import { mixer } from "../stores/mixer.svelte";
  import { settings } from "../stores/settings.svelte";
  import { stripTitle } from "../strips";
  import type { ChannelState } from "../types";

  let { channel }: { channel: ChannelState } = $props();

  const pan = $derived(channel.pan ?? 0.5);

  onDestroy(() => mixer.endDrag("pan", channel.id));
</script>

<div class={["pan", { off: settings.values.concert }]} style:--value={pan} style:--from={Math.min(pan, 0.5)} style:--size={Math.abs(pan - 0.5)}>
  <input
    type="range"
    min="0"
    max="1"
    step="0.01"
    value={pan}
    aria-label={`Panorama ${stripTitle(channel.id)}`}
    aria-valuetext={panDescription(pan)}
    title={settings.values.concert ? "Bloqueado en modo concierto" : "Doble clic para centrar"}
    disabled={settings.values.concert}
    oninput={(e) => mixer.setPan(channel.id, e.currentTarget.valueAsNumber)}
    ondblclick={() => mixer.setPan(channel.id, 0.5)}
    onpointerdown={() => mixer.beginDrag("pan", channel.id)}
    onpointerup={() => mixer.endDrag("pan", channel.id)}
    onpointercancel={() => mixer.endDrag("pan", channel.id)}
  />
  <!-- Como en el fader, el dibujo va aparte del input (WebKitGTK). -->
  <div class="rail" aria-hidden="true"><i></i></div>
  <div class="knob" aria-hidden="true"></div>
  <div class="legend mono" aria-hidden="true">
    <b class:side={pan < 0.495}>L</b>
    <b>{panText(pan)}</b>
    <b class:side={pan > 0.505}>R</b>
  </div>
</div>

<style>
  .off {
    opacity: 0.45;
  }
  .pan {
    position: relative;
    flex: none;
    height: 40px;
  }
  input {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 24px;
    margin: 0;
    opacity: 0;
    cursor: pointer;
    touch-action: pan-y;
    z-index: 1;
  }
  .rail {
    position: absolute;
    top: 6px;
    left: 0;
    right: 0;
    height: 12px;
    border-radius: 3px;
    background: var(--pz);
  }
  .rail i {
    position: absolute;
    top: 0;
    bottom: 0;
    left: calc(var(--from) * 100%);
    width: calc(var(--size) * 100%);
    background: var(--ac);
    opacity: 0.55;
  }
  .rail::after {
    content: "";
    position: absolute;
    left: 50%;
    top: -2px;
    bottom: -2px;
    width: 2px;
    margin-left: -1px;
    background: var(--mu);
  }
  .knob {
    position: absolute;
    top: 1px;
    left: calc(var(--value) * (100% - 8px));
    width: 8px;
    height: 22px;
    border-radius: 2px;
    background: var(--cap);
    pointer-events: none;
  }
  input:focus-visible ~ .knob {
    outline: 2px solid var(--ac);
    outline-offset: 2px;
  }
  .legend {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: var(--mu);
  }
  .legend b {
    font-weight: 500;
    padding: 0 3px;
    border-radius: 3px;
  }
  .legend b.side {
    background: var(--ac);
    color: var(--ink);
  }
  @media (max-width: 699.98px), (pointer: coarse) {
    .pan {
      height: 58px;
    }
    input {
      height: 44px;
    }
    .rail {
      top: 16px;
    }
    .knob {
      top: 6px;
      height: 32px;
    }
  }
</style>
