<script lang="ts">
  // Spec 061: la tira de un grupo. Su fader mueve a sus canales los mismos dB.
  import { STRIP_COLORS } from "../colors";
  import { formatDb } from "../fader";
  import { groups } from "../stores/groups.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { SYMBOLS, type SymbolId } from "../symbols";
  import type { Group } from "../types";
  import FaderKnob from "./FaderKnob.svelte";
  import Icon from "./Icon.svelte";

  let { group, onedit }: { group: Group; onedit: () => void } = $props();

  const color = $derived(STRIP_COLORS[group.color] ?? STRIP_COLORS[0]);
  const symbol = $derived(group.symbol in SYMBOLS ? (group.symbol as SymbolId) : null);
  const muted = $derived(groups.muted(group));
  const soloed = $derived(groups.soloed(group));
  const count = $derived(group.members.length === 1 ? "1 canal" : `${group.members.length} canales`);
</script>

<div class={["strip", { muted }]}>
  <button
    class={["head", { inverted: color.inverted }]}
    style:--hue={color.hue}
    aria-label={`Abrir grupo ${group.name}`}
    onclick={() => (nav.group = group.id)}
  >
    {#if symbol}<Icon path={SYMBOLS[symbol].icon} />{/if}
    <span class="name">{group.name}</span>
  </button>
  <span class="count muted-text">{count}</span>
  <button class="edit" aria-label={`Editar grupo ${group.name}`} onclick={onedit}>Editar</button>

  <div class="fader">
    <div class="track" aria-hidden="true"></div>
    <FaderKnob
      value={group.level}
      label={`Nivel del grupo ${group.name}`}
      valueText={`${formatDb(group.db)} dB`}
      disabled={group.members.length === 0}
      onchange={(v) => groups.setLevel(group.id, v)}
      ondrag={(on) =>
        on ? mixer.beginDrag("fader", `group${group.id}`) : mixer.endDrag("fader", `group${group.id}`)}
    />
  </div>

  <span class="db mono">{formatDb(group.db)}</span>
  <button
    class="solo"
    aria-label={`Solo grupo ${group.name}`}
    aria-pressed={soloed}
    onclick={() => groups.toggleSolo(group.id)}
  >
    Solo
  </button>
  <button
    class="mute"
    aria-label={`Mute grupo ${group.name}`}
    aria-pressed={muted}
    onclick={() => groups.toggleMute(group.id)}
  >
    Mute
  </button>
</div>

<style>
  .strip {
    flex: 0 0 var(--strip-w);
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 0 5px 8px;
    background: var(--p);
    border-radius: 8px;
    overflow: hidden;
    min-height: 0;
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
  .head > :global(svg) {
    width: 19px;
    height: 19px;
  }
  .name {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .count {
    font-size: 12px;
    text-align: center;
    white-space: nowrap;
  }
  .edit {
    flex: none;
    min-height: 40px;
    padding: 0;
  }
  .fader {
    --cap-w: 36px;
    --axis: 50%;
    position: relative;
    flex: 1;
    min-height: 100px;
  }
  .track {
    position: absolute;
    top: 16px;
    bottom: 16px;
    left: var(--axis);
    width: 6px;
    margin-left: -3px;
    border-radius: 3px;
    background: var(--pz);
  }
  .db {
    text-align: center;
    font-size: 14px;
  }
  .solo,
  .mute {
    flex: none;
    width: 100%;
    min-height: 44px;
    padding: 0;
    font-weight: 600;
  }
  .solo[aria-pressed="true"] {
    background: var(--am);
    color: var(--am-ink);
  }
  .mute[aria-pressed="true"] {
    background: var(--ro);
    color: var(--on-ro);
  }
  @media (max-width: 699.98px), (pointer: coarse) {
    .edit {
      min-height: 44px;
    }
  }
</style>
