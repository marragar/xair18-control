<script lang="ts">
  import { onDestroy } from "svelte";
  import { STRIP_COLORS } from "../colors";
  import { formatDb } from "../fader";
  import { meters } from "../stores/meters.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { settings } from "../stores/settings.svelte";
  import { symbolOf } from "../stores/symbols";
  import { SYMBOLS } from "../symbols";
  import Icon from "./Icon.svelte";
  import Meter from "./Meter.svelte";
  import ReductionBar from "./ReductionBar.svelte";
  import PanControl from "./PanControl.svelte";
  import {
    defaultName,
    hasComp,
    hasFxSends,
    hasGate,
    hasSends,
    isStereo,
    linkedPair,
    showsPan,
    stripLabel,
    stripTitle,
  } from "../strips";
  import type { SendTarget } from "../strips";
  import type { ChannelState } from "../types";

  /** Con `to`, el fader mueve lo que la tira manda alli (specs 027 y 028). */
  let { channel, to = null }: { channel: ChannelState; to?: SendTarget | null } = $props();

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

  const color = $derived(STRIP_COLORS[channel.color] ?? STRIP_COLORS[0]);
  const title = $derived(stripTitle(channel.id));
  const symbol = $derived(symbolOf(channel));
  const name = $derived(channel.name || defaultName(channel.id));

  const sending = $derived(
    to !== null && (to.kind === "bus" ? hasSends(channel.id) : hasFxSends(channel.id)),
  );
  const send = $derived(
    !sending
      ? undefined
      : to!.kind === "bus"
        ? mixer.send(channel.id, to!.n)
        : mixer.fxSend(channel.id, to!.n),
  );
  // Mientras se lee un envio el fader esta quieto en cero y no se puede tocar.
  const level = $derived(sending ? (send?.level ?? 0) : channel.fader);
  const db = $derived(sending ? (send?.db ?? null) : channel.db);
  const reading = $derived(sending && !send);
  const what = $derived(
    sending
      ? `Envío de ${title} al ${to!.kind === "bus" ? "bus" : "efecto"} ${to!.n}`
      : `Fader ${title}`,
  );

  // Spec 072: la tira sobre la que actua el teclado.
  const marked = $derived(
    nav.section === "mix" && nav.marked && nav.selected === channel.id && settings.values.useShortcuts,
  );

  // Spec 020: los niveles se piden mientras haya alguna tira a la vista.
  $effect(() => meters.watch("strips"));

  const ZERO_DB = 0.75;
  /** Pixeles que hay que mover el mando para que empiece el arrastre. */
  const THRESHOLD = 4;
  const DOUBLE_TAP_MS = 350;

  let input: HTMLInputElement;
  let drag: { y: number; value: number; moved: boolean } | null = null;
  let lastTap = -DOUBLE_TAP_MS;

  function set(value: number): void {
    const next = Math.min(1, Math.max(0, value));
    if (!sending) mixer.setFader(channel.id, next);
    else if (to!.kind === "bus") mixer.setSendLevel(channel.id, to!.n, next);
    else mixer.setFxSendLevel(channel.id, to!.n, next);
  }

  /** Lo que se esta arrastrando, para que la mesa no lo pise. */
  function dragging(on: boolean): void {
    const control = !sending ? "fader" : to!.kind === "bus" ? "send" : "fxsend";
    const id = sending ? `${channel.id}:${to!.n}` : channel.id;
    if (on) mixer.beginDrag(control, id);
    else mixer.endDrag(control, id);
  }

  // Spec 070, "Evitar saltos": solo se mueve arrastrando el mando, y en
  // relativo, para que agarrarlo por un borde no lo cambie.
  function grab(event: PointerEvent & { currentTarget: HTMLElement }): void {
    if (event.button !== 0 || reading) return;
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    input.focus({ preventScroll: true });
    drag = { y: event.clientY, value: level, moved: false };
    dragging(true);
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
    dragging(false);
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
    set(level + sign * settings.fineStep);
  }

  // Si se cambia de seccion en pleno arrastre no llega el pointerup, y los
  // eventos de la mesa quedarian ignorados para este canal.
  onDestroy(() => dragging(false));
</script>

<div
  class={["strip", { muted: channel.muted, marked }]}
  {@attach (node) => {
    if (marked) node.scrollIntoView({ block: "nearest", inline: "nearest" });
  }}
>
  <button
    class={["head", { inverted: color.inverted }]}
    style:--hue={color.hue}
    aria-label={`Abrir ${title}${channel.name ? `: ${channel.name}` : ""}`}
    onclick={() => nav.openChannel(channel.id)}
  >
    <span class="number mono">
      {stripLabel(channel.id)}
      {#if channel.phantom}<span class="phantom">48V</span>{/if}
      {#if symbol}<Icon path={SYMBOLS[symbol].icon} />{/if}
    </span>
    {#if name}
      <span class="name">{name}</span>
    {/if}
  </button>

  {#if channel.id.startsWith("bus")}
    <span class={["link", { empty: !channel.linked }]}>
      {channel.linked ? `Enlazado ${linkedPair(channel.id)}` : ""}
    </span>
  {/if}

  <!-- Los huecos alinean las escalas de unas tiras con otras. El paneo es el
       principal, asi que no se ensena mientras se ajusta un envio. -->
  {#if showsPan(channel) && !sending}
    <PanControl {channel} />
  {:else}
    <div class="pan-gap"></div>
  {/if}

  <div class={["fader", { guarded: settings.values.guardFaders, sending }]}>
    {#if settings.values.dbScale}
      <div class="scale mono" aria-hidden="true">
        {#each MARKS as mark (mark.top)}
          <span style:top="{mark.top}%">{mark.label}</span>
        {/each}
      </div>
    {/if}
    <div class="meter">
      <Meter
        reading={meters.reading("strips", channel.id)}
        label={`Nivel ${title}`}
        channels={isStereo(channel.id) ? 2 : 1}
      />
    </div>
    <div class="reductions">
      {#if hasGate(channel.id)}
        <ReductionBar id={channel.id} by="gate" label={`Cuánto baja el gate, ${title}`} />
      {/if}
      {#if hasComp(channel.id)}
        <ReductionBar id={channel.id} by="comp" label={`Cuánto baja el compresor, ${title}`} />
      {/if}
    </div>
    <div class="track" aria-hidden="true"></div>
    <input
      bind:this={input}
      type="range"
      min="0"
      max="1"
      step="0.001"
      value={level}
      disabled={reading}
      aria-label={what}
      aria-valuetext={`${formatDb(db)} dB`}
      oninput={(e) => set(e.currentTarget.valueAsNumber)}
      onkeydown={arrows}
      ondblclick={() => settings.values.doubleTapZero && set(ZERO_DB)}
      onpointerdown={() => dragging(true)}
      onpointerup={() => dragging(false)}
      onpointercancel={() => dragging(false)}
    />
    <!-- El mando que se ve. WebKitGTK pinta descolocado el del propio input, asi
         que el input queda invisible y solo atiende raton, dedo y teclado. -->
    <div
      class="cap"
      role="presentation"
      style:--value={level}
      aria-hidden="true"
      onpointerdown={settings.values.guardFaders ? grab : undefined}
      onpointermove={move}
      onpointerup={release}
      onpointercancel={release}
    ></div>
  </div>

  <span class="db mono">{reading ? "…" : formatDb(db)}</span>

  {#if channel.solo !== null}
    <button
      class="solo"
      aria-label={`Solo ${title}`}
      aria-pressed={channel.solo}
      onclick={() => mixer.toggleSolo(channel.id)}
    >
      Solo
    </button>
  {:else}
    <div class="solo-gap"></div>
  {/if}

  <button
    class="mute"
    aria-label={`Mute ${title}`}
    aria-pressed={channel.muted}
    onclick={() => mixer.toggleMute(channel.id)}
  >
    Mute
  </button>
</div>

<style>
  .strip {
    flex: 1 0 var(--strip-w);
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
  .marked {
    box-shadow: inset 0 0 0 2px var(--ac);
  }
  .head {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-width: 0;
    min-height: 48px;
    margin: 0 -5px;
    padding: 4px;
    border-radius: 0;
    background: var(--hue);
    color: var(--ch-ink);
    font-weight: 600;
    line-height: 1.15;
  }
  .head:hover:not(:disabled) {
    background: var(--hue);
    filter: brightness(1.1);
  }
  .head.inverted,
  .head.inverted:hover:not(:disabled) {
    background: var(--ch-inv-bg);
    color: var(--hue);
    box-shadow: inset 0 -3px var(--hue);
  }
  .number {
    display: flex;
    align-items: center;
    gap: 3px;
    font-size: 13px;
  }
  .number > :global(svg) {
    width: 19px;
    height: 19px;
  }
  /* Con los 48 V al lado hay que apretarse. */
  .phantom + :global(svg) {
    width: 16px;
    height: 16px;
  }
  .phantom {
    padding: 0 1px;
    border-radius: 3px;
    background: var(--am);
    color: var(--am-ink);
    font-size: 10px;
  }
  .name {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .muted .head {
    opacity: 0.62;
  }
  .link {
    flex: none;
    margin: -6px -5px 0;
    padding: 2px;
    background: var(--ac);
    color: var(--ink);
    font-size: 12px;
    font-weight: 600;
    text-align: center;
    min-height: 20px;
    white-space: nowrap;
    overflow: hidden;
  }
  .link.empty {
    background: transparent;
  }
  .pan-gap {
    flex: none;
    height: 40px;
  }
  .solo-gap {
    flex: none;
    height: 40px;
  }
  .fader {
    /* El recorrido va desplazado para dejar sitio al medidor. Con el ancho
       normal (68 px) no sobra ni un pixel: escala, medidor, mando y barras. */
    --cap-w: 36px;
    --axis: calc(50% + 8px);
    position: relative;
    flex: 1;
    min-height: 130px;
  }
  /* El centro del mando (32 px de alto) se mueve entre 16 px y alto - 16 px. */
  .scale,
  .meter,
  .reductions,
  .track {
    position: absolute;
    top: 16px;
    bottom: 16px;
  }
  .scale {
    left: 0;
    right: 0;
    font-size: 10px;
    color: var(--mu);
  }
  .scale span {
    position: absolute;
    left: 0;
    transform: translateY(-50%);
  }
  .meter {
    left: calc(var(--axis) - var(--cap-w) / 2 - 7px);
    width: 7px;
  }
  /* A la derecha del mando. */
  .reductions {
    left: calc(var(--axis) + var(--cap-w) / 2 + 1px);
    display: flex;
    gap: 1px;
  }
  .track {
    left: var(--axis);
    width: 6px;
    margin-left: -3px;
    border-radius: 3px;
    background: var(--pz);
  }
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
  .guarded input[type="range"] {
    pointer-events: none;
  }
  .guarded .cap {
    pointer-events: auto;
    touch-action: pan-x;
    cursor: grab;
  }
  /* Zona para agarrar, algo mayor que el mando. */
  .guarded .cap::before {
    content: "";
    position: absolute;
    inset: -6px -8px;
  }
  input:focus-visible + .cap {
    outline: 2px solid var(--ac);
    outline-offset: 2px;
  }
  /* Que se note que no es el fader principal. */
  .sending .cap {
    background: linear-gradient(var(--ac) 46%, var(--pz) 46%, var(--pz) 54%, var(--ac) 54%);
  }
  /* Tira estrecha, 58 px: todo mas justo. */
  :global(:root[data-strip-width="estrecho"]) .strip {
    padding: 0 3px 8px;
  }
  :global(:root[data-strip-width="estrecho"]) .head {
    margin: 0 -3px;
  }
  :global(:root[data-strip-width="estrecho"]) .fader {
    --cap-w: 30px;
    --axis: calc(50% + 7px);
  }
  :global(:root[data-strip-width="estrecho"]) .reductions {
    --bar-w: 2px;
    margin-left: -1px;
  }
  .db {
    text-align: center;
    font-size: 14px;
    min-height: 1.35em;
  }
  .solo,
  .mute {
    flex: none;
    width: 100%;
    min-height: 40px;
    padding: 0;
    font-weight: 600;
  }
  .solo[aria-pressed="true"] {
    background: var(--am);
    color: var(--am-ink);
  }
  .muted .mute {
    background: var(--ro);
    color: var(--on-ro);
  }

  @media (max-width: 699.98px) {
    .pan-gap {
      height: 58px;
    }
    .solo-gap {
      height: 44px;
    }
    .strip {
      flex: 0 0 var(--strip-w);
    }
    .solo,
    .mute {
      min-height: 44px;
    }
  }
</style>
