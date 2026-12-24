<script lang="ts">
  // Spec 013: todas las tiras colocadas de izquierda a derecha, arrastrables.
  import { onDestroy } from "svelte";
  import { STRIP_COLORS } from "../colors";
  import { panDescription } from "../pan";
  import { mixer } from "../stores/mixer.svelte";
  import { settings } from "../stores/settings.svelte";
  import { showsPan, stripLabel, stripTitle } from "../strips";
  import type { ChannelState } from "../types";

  let { channels: all }: { channels: ChannelState[] } = $props();

  type Panned = ChannelState & { pan: number };
  const channels = $derived(all.filter((c): c is Panned => showsPan(c)));

  const CHIP = 92;
  const ROW = 30;
  let width = $state(0);
  let held = $state<string | null>(null);
  /** Filas congeladas mientras se arrastra, para que nada salte. */
  let frozen = $state.raw<Map<string, number> | null>(null);

  const rows = $derived.by(() => {
    const taken: number[][] = [];
    const out = new Map<string, number>();
    for (const c of channels) {
      const x = c.pan * Math.max(0, width - CHIP);
      let row = taken.findIndex((xs) => xs.every((other) => Math.abs(other - x) >= CHIP + 4));
      if (row < 0) row = taken.push([]) - 1;
      taken[row].push(x);
      out.set(c.id, row);
    }
    return out;
  });
  const shown = $derived(frozen ?? rows);
  const height = $derived((Math.max(0, ...shown.values()) + 1) * ROW + 8);

  function move(event: PointerEvent, id: string): void {
    if (held !== id) return;
    const box = (event.currentTarget as HTMLElement).parentElement!.getBoundingClientRect();
    const value = (event.clientX - box.left - CHIP / 2) / Math.max(1, box.width - CHIP);
    mixer.setPan(id, Math.min(1, Math.max(0, value)));
  }

  function grab(event: PointerEvent, id: string): void {
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    frozen = rows;
    held = id;
    mixer.beginDrag("pan", id);
  }

  function release(): void {
    if (held) mixer.endDrag("pan", held);
    held = null;
    frozen = null;
  }

  function nudge(event: KeyboardEvent, c: Panned): void {
    const by = event.key === "ArrowLeft" ? -0.02 : event.key === "ArrowRight" ? 0.02 : 0;
    if (!by) return;
    event.preventDefault();
    mixer.setPan(c.id, Math.min(1, Math.max(0, c.pan + by)));
  }

  onDestroy(release);
</script>

<div
  class="panorama"
  role="group"
  aria-label="Dónde suena cada canal, de izquierda a derecha"
  bind:clientWidth={width}
  style:height="{height}px"
>
  <span class="side left" aria-hidden="true">L</span>
  <span class="side right" aria-hidden="true">R</span>
  <hr aria-hidden="true" />
  {#each channels as c (c.id)}
    {@const color = STRIP_COLORS[c.color] ?? STRIP_COLORS[0]}
    <div
      class={["chip", { muted: c.muted, held: held === c.id }]}
      role="slider"
      tabindex="0"
      aria-disabled={settings.values.concert}
      aria-label={`Panorama de ${c.name || stripTitle(c.id)}`}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(c.pan * 100)}
      aria-valuetext={panDescription(c.pan)}
      style:--hue={color.hue}
      style:left="{c.pan * Math.max(0, width - CHIP)}px"
      style:top="{(shown.get(c.id) ?? 0) * ROW + 4}px"
      onpointerdown={(e) => grab(e, c.id)}
      onpointermove={(e) => move(e, c.id)}
      onpointerup={release}
      onpointercancel={release}
      ondblclick={() => mixer.setPan(c.id, 0.5)}
      onkeydown={(e) => nudge(e, c)}
    >
      <b class="mono">{stripLabel(c.id)}</b>
      <span>{c.name}</span>
    </div>
  {/each}
</div>

<style>
  .panorama {
    position: relative;
    flex: none;
    max-height: 40%;
    background: var(--p);
    border-radius: 8px;
    overflow-x: hidden;
    overflow-y: auto;
    touch-action: none;
  }
  hr {
    position: absolute;
    left: 50%;
    top: 0;
    bottom: 0;
    margin: 0;
    border: 0;
    border-left: 2px dashed var(--ln);
  }
  .side {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
    font-size: 34px;
    font-weight: 600;
    color: var(--p3);
  }
  .left {
    left: 14px;
  }
  .right {
    right: 14px;
  }
  .chip {
    position: absolute;
    z-index: 1;
    width: 92px;
    height: 26px;
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 0 7px;
    border-radius: 6px;
    background: var(--hue);
    color: var(--ch-ink);
    font-size: 14px;
    font-weight: 600;
    cursor: grab;
    user-select: none;
  }
  .chip[aria-disabled="true"] {
    cursor: default;
  }
  .chip span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chip.muted {
    opacity: 0.4;
  }
  .chip.held {
    z-index: 2;
    outline: 2px solid var(--tx);
    cursor: grabbing;
  }
</style>
