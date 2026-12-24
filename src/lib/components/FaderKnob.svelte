<script lang="ts">
  // El mando de un fader vertical: el de una tira (spec 002) y el de un grupo
  // (spec 061). Va dentro de un contenedor con posicion relativa que fija
  // `--axis` (donde cae el centro) y `--cap-w` (su ancho).
  import { onDestroy } from "svelte";
  import { settings } from "../stores/settings.svelte";

  let {
    value,
    label,
    valueText,
    disabled = false,
    accent = false,
    onchange,
    ondrag,
  }: {
    /** 0..1. */
    value: number;
    label: string;
    valueText: string;
    disabled?: boolean;
    /** Que se note que no es un fader principal. */
    accent?: boolean;
    onchange: (value: number) => void;
    /** Empieza o acaba un arrastre. */
    ondrag: (on: boolean) => void;
  } = $props();

  const ZERO_DB = 0.75;
  /** Pixeles que hay que mover el mando para que empiece el arrastre. */
  const THRESHOLD = 4;
  const DOUBLE_TAP_MS = 350;

  let input: HTMLInputElement;
  let drag: { y: number; value: number; moved: boolean } | null = null;
  let lastTap = -DOUBLE_TAP_MS;

  function set(next: number): void {
    onchange(Math.min(1, Math.max(0, next)));
  }

  // Spec 070, "Evitar saltos": solo se mueve arrastrando el mando, y en
  // relativo, para que agarrarlo por un borde no lo cambie.
  function grab(event: PointerEvent & { currentTarget: HTMLElement }): void {
    if (event.button !== 0 || disabled) return;
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    input.focus({ preventScroll: true });
    drag = { y: event.clientY, value, moved: false };
    ondrag(true);
  }

  function move(event: PointerEvent & { currentTarget: HTMLElement }): void {
    if (!drag) return;
    if (!drag.moved) {
      if (Math.abs(drag.y - event.clientY) < THRESHOLD) return;
      drag.moved = true;
      drag.y = event.clientY;
      return;
    }
    const cap = event.currentTarget;
    const travel = (cap.parentElement?.clientHeight ?? 0) - cap.offsetHeight;
    if (travel > 0) set(drag.value + (drag.y - event.clientY) / travel);
  }

  function release(event: PointerEvent): void {
    if (!drag) return;
    const tapped = !drag.moved && event.type === "pointerup";
    drag = null;
    ondrag(false);
    if (!tapped || !settings.values.doubleTapZero) return;
    if (event.timeStamp - lastTap < DOUBLE_TAP_MS) {
      lastTap = -DOUBLE_TAP_MS;
      set(ZERO_DB);
    } else {
      lastTap = event.timeStamp;
    }
  }

  function arrows(event: KeyboardEvent): void {
    const sign = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1 }[event.key];
    if (!sign) return;
    event.preventDefault();
    set(value + sign * settings.fineStep);
  }

  // Si se cambia de seccion en pleno arrastre no llega el pointerup, y los
  // eventos de la mesa quedarian ignorados para este canal.
  onDestroy(() => ondrag(false));
</script>

<input
  bind:this={input}
  class={{ guarded: settings.values.guardFaders }}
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
  ondblclick={() => settings.values.doubleTapZero && set(ZERO_DB)}
  onpointerdown={() => ondrag(true)}
  onpointerup={() => ondrag(false)}
  onpointercancel={() => ondrag(false)}
/>
<!-- El mando que se ve. WebKitGTK pinta descolocado el del propio input, asi
     que el input queda invisible y solo atiende raton, dedo y teclado. -->
<div
  class={["cap", { accent, guarded: settings.values.guardFaders }]}
  role="presentation"
  style:--value={value}
  aria-hidden="true"
  onpointerdown={settings.values.guardFaders ? grab : undefined}
  onpointermove={move}
  onpointerup={release}
  onpointercancel={release}
></div>

<style>
  input[type="range"] {
    position: absolute;
    top: 0;
    left: var(--axis);
    width: var(--cap-w);
    height: 100%;
    margin: 0 0 0 calc(var(--cap-w) / -2);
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
    width: var(--cap-w);
    height: 32px;
  }
  input[type="range"]::-moz-range-thumb {
    width: var(--cap-w);
    height: 32px;
    border: 0;
  }
  .cap {
    position: absolute;
    top: calc((100% - 32px) * (1 - var(--value)));
    left: var(--axis);
    width: var(--cap-w);
    height: 32px;
    margin-left: calc(var(--cap-w) / -2);
    border-radius: 5px;
    background: linear-gradient(var(--cap) 46%, var(--pz) 46%, var(--pz) 54%, var(--cap) 54%);
    box-shadow: 0 2px 5px #000a;
    pointer-events: none;
  }
  input.guarded {
    pointer-events: none;
  }
  .cap.guarded {
    pointer-events: auto;
    touch-action: pan-x;
    cursor: grab;
  }
  /* Zona para agarrar, algo mayor que el mando. */
  .cap.guarded::before {
    content: "";
    position: absolute;
    inset: -6px -8px;
  }
  input:focus-visible + .cap {
    outline: 2px solid var(--ac);
    outline-offset: 2px;
  }
  .cap.accent {
    background: linear-gradient(var(--ac) 46%, var(--pz) 46%, var(--pz) 54%, var(--ac) 54%);
  }
</style>
