<script lang="ts">
  import { STRIP_COLORS } from "../colors";
  import { formatDb } from "../fader";
  import { groups } from "../stores/groups.svelte";
  import { meters } from "../stores/meters.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { settings } from "../stores/settings.svelte";
  import { symbolOf } from "../stores/symbols";
  import { SYMBOLS } from "../symbols";
  import FaderKnob from "./FaderKnob.svelte";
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

  function set(value: number): void {
    if (!sending) mixer.setFader(channel.id, value);
    else if (to!.kind === "bus") mixer.setSendLevel(channel.id, to!.n, value);
    else mixer.setFxSendLevel(channel.id, to!.n, value);
  }

  /** Lo que se esta arrastrando, para que la mesa no lo pise. */
  function dragging(on: boolean): void {
    const control = !sending ? "fader" : to!.kind === "bus" ? "send" : "fxsend";
    const id = sending ? `${channel.id}:${to!.n}` : channel.id;
    if (on) mixer.beginDrag(control, id);
    else mixer.endDrag(control, id);
  }

  // Spec 061: en "Elegir varios", o con Ctrl+Mayus, tocar la cabecera la elige.
  const picked = $derived(groups.picked.includes(channel.id));

  function head(event: MouseEvent): void {
    if (groups.picking || (event.ctrlKey && event.shiftKey)) groups.pick(channel.id);
    else nav.openChannel(channel.id);
  }
</script>

<div
  class={["strip", { muted: channel.muted, marked: marked || picked }]}
  {@attach (node) => {
    if (marked) node.scrollIntoView({ block: "nearest", inline: "nearest" });
  }}
>
  <button
    class={["head", { inverted: color.inverted }]}
    style:--hue={color.hue}
    aria-label={`${groups.picking ? "Elegir" : "Abrir"} ${title}${channel.name ? `: ${channel.name}` : ""}`}
    aria-pressed={groups.picking ? picked : undefined}
    onclick={head}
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

  <div class="fader">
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
    <FaderKnob
      value={level}
      label={what}
      valueText={`${formatDb(db)} dB`}
      disabled={reading}
      accent={sending}
      onchange={set}
      ondrag={dragging}
    />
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
    .strip {
      flex: 0 0 var(--strip-w);
    }
  }
  @media (max-width: 699.98px), (pointer: coarse) {
    .pan-gap {
      height: 58px;
    }
    .solo-gap {
      height: 44px;
    }
    .solo,
    .mute {
      min-height: 44px;
    }
  }
</style>
