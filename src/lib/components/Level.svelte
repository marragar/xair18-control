<script lang="ts">
  // Spec 027: nivel horizontal de un envio o de un bus. Respeta los mismos
  // ajustes que los faders de las tiras (spec 070).
  import { onDestroy } from "svelte";
  import { settings } from "../stores/settings.svelte";

  let {
    value,
    label,
    valueText,
    hue = "var(--ac)",
    disabled = false,
    zero = 0.75,
    onchange,
    ondrag,
  }: {
    /** Normalizado 0..1. */
    value: number;
    label: string;
    valueText: string;
    hue?: string;
    /** Se ve pero no se puede mover. */
    disabled?: boolean;
    /** Adonde lleva el doble toque: 0 dB. `null` si el mando no tiene ese punto. */
    zero?: number | null;
    onchange: (value: number) => void;
    /** true al agarrar, false al soltar. */
    ondrag: (dragging: boolean) => void;
  } = $props();

  const THRESHOLD = 4;
  const DOUBLE_TAP_MS = 350;

  let input: HTMLInputElement;
  let drag: { x: number; value: number; moved: boolean } | null = null;
  let lastTap = -DOUBLE_TAP_MS;

  function set(next: number): void {
    onchange(Math.min(1, Math.max(0, next)));
  }

  function grab(event: PointerEvent & { currentTarget: HTMLElement }): void {
    if (disabled || event.button !== 0) return;
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    input.focus({ preventScroll: true });
    drag = { x: event.clientX, value, moved: false };
    ondrag(true);
  }

  function move(event: PointerEvent & { currentTarget: HTMLElement }): void {
    if (!drag) return;
    if (!drag.moved) {
      if (Math.abs(event.clientX - drag.x) < THRESHOLD) return;
      drag.moved = true;
      drag.x = event.clientX;
      return;
    }
    const cap = event.currentTarget;
    const travel = (cap.parentElement?.clientWidth ?? 0) - cap.offsetWidth;
    if (travel > 0) set(drag.value + (event.clientX - drag.x) / travel);
  }

  function release(event: PointerEvent): void {
    if (!drag) return;
    const tapped = !drag.moved && event.type === "pointerup";
    drag = null;
    ondrag(false);
    if (!tapped || !settings.values.doubleTapZero || zero === null) return;
    if (event.timeStamp - lastTap < DOUBLE_TAP_MS) {
      lastTap = -DOUBLE_TAP_MS;
      set(zero);
    } else {
      lastTap = event.timeStamp;
    }
  }

  function arrows(event: KeyboardEvent): void {
    const sign = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1 }[event.key];
    if (!sign) return;
    event.preventDefault();
    set(value + sign * (settings.values.fineKeys ? 0.002 : 0.01));
  }

  onDestroy(() => ondrag(false));
</script>

<div class={["level", { guarded: settings.values.guardFaders, off: disabled }]} style:--value={value} style:--hue={hue}>
  <div class="track" aria-hidden="true"><i></i></div>
  <input
    bind:this={input}
    type="range"
    min="0"
    max="1"
    step="0.001"
    {value}
    {disabled}
    aria-label={label}
    aria-valuetext={valueText}
    oninput={(e) => set(e.currentTarget.valueAsNumber)}
    onkeydown={arrows}
    ondblclick={() => !disabled && zero !== null && settings.values.doubleTapZero && set(zero)}
    onpointerdown={() => ondrag(true)}
    onpointerup={() => ondrag(false)}
    onpointercancel={() => ondrag(false)}
  />
  <div
    class="cap"
    role="presentation"
    aria-hidden="true"
    onpointerdown={settings.values.guardFaders ? grab : undefined}
    onpointermove={move}
    onpointerup={release}
    onpointercancel={release}
  ></div>
</div>

<style>
  .level {
    position: relative;
    height: 36px;
    min-width: 0;
  }
  .track {
    position: absolute;
    top: 50%;
    right: 14px;
    left: 14px;
    height: 6px;
    margin-top: -3px;
    border-radius: 3px;
    background: var(--pz);
  }
  .track i {
    display: block;
    width: calc(var(--value) * 100%);
    height: 100%;
    border-radius: 3px;
    background: var(--hue);
  }
  input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    padding: 0;
    appearance: none;
    opacity: 0;
    /* Deslizar en vertical sigue desplazando la lista. */
    touch-action: pan-y;
    cursor: pointer;
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: 28px;
    height: 36px;
  }
  input::-moz-range-thumb {
    width: 28px;
    height: 36px;
    border: 0;
  }
  .cap {
    position: absolute;
    top: 4px;
    left: calc((100% - 28px) * var(--value));
    width: 28px;
    height: 28px;
    border-radius: 5px;
    background: linear-gradient(90deg, var(--cap) 45%, var(--pz) 45%, var(--pz) 55%, var(--cap) 55%);
    box-shadow: 0 2px 5px #000a;
    pointer-events: none;
  }
  .guarded input {
    pointer-events: none;
  }
  .guarded .cap {
    pointer-events: auto;
    touch-action: pan-y;
    cursor: grab;
  }
  .guarded .cap::before {
    content: "";
    position: absolute;
    inset: -6px -10px;
  }
  .off {
    opacity: 0.45;
  }
  .off input,
  .off .cap {
    cursor: default;
  }
  input:focus-visible + .cap {
    outline: 2px solid var(--ac);
    outline-offset: 2px;
  }
  /* Con el dedo, la zona para agarrar mide 44 px (spec 053). */
  @media (max-width: 699.98px), (pointer: coarse) {
    .level {
      height: 44px;
    }
    .cap {
      top: 8px;
    }
    .guarded .cap::before {
      inset: -8px -10px;
    }
  }
</style>
