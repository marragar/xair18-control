<script lang="ts">
  // Spec 029: que efecto lleva insertado una tira y si la senal pasa por el.
  import { untrack } from "svelte";
  import { EFFECTS } from "../effects";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { settings } from "../stores/settings.svelte";
  import { displayName, insertSlots, stripTitle } from "../strips";
  import type { ChannelState } from "../types";

  let { channel }: { channel: ChannelState } = $props();

  const insert = $derived(mixer.inserts[channel.id]);
  const slots = $derived(insertSlots(channel.id));
  const chosen = $derived(slots.find((s) => s.slot === insert?.slot));
  const locked = $derived(settings.values.concert);
  let read = $state(false);

  // La tarjeta se monta de nuevo con cada tira. Se leen todos los inserts para
  // saber que huecos estan ocupados.
  untrack(() => {
    void mixer.loadInserts().then(() => (read = true));
    void mixer.loadEffects();
  });

  /** Las otras tiras que usan ese procesador (o ese lado). */
  function users(fx: number, side: string): string {
    return mixer.channels
      .filter((other) => {
        if (other.id === channel.id) return false;
        const theirs = insertSlots(other.id).find((s) => s.slot === mixer.inserts[other.id]?.slot);
        // El master ocupa el procesador entero: choca con los dos lados.
        return theirs?.fx === fx && (!side || !theirs.side || theirs.side === side);
      })
      .map(displayName)
      .join(", ");
  }

  function label(fx: number, side: string): string {
    const type = mixer.effects[fx];
    const name = type === undefined ? "" : ` · ${EFFECTS[type].name}`;
    const used = users(fx, side);
    return `FX ${fx}${side ? ` ${side}` : ""}${name}${used ? ` (en ${used})` : ""}`;
  }

  const clash = $derived(chosen ? users(chosen.fx, chosen.side) : "");

  function openEffect(): void {
    if (!chosen) return;
    nav.processor = chosen.fx;
    nav.go("effects");
  }
</script>

<div class="card insert">
  <h2>Insert</h2>
  {#if insert}
    <label>
      Efecto insertado
      <select
        class="field"
        value={String(insert.slot)}
        disabled={locked}
        onchange={(e) => void mixer.setInsertSlot(channel.id, Number(e.currentTarget.value))}
      >
        <option value="0">Ninguno</option>
        {#each slots as s (s.slot)}
          <option value={String(s.slot)}>{label(s.fx, s.side)}</option>
        {/each}
      </select>
    </label>
    <button
      class="power"
      aria-pressed={insert.on}
      disabled={locked || !chosen}
      onclick={() => void mixer.setInsertOn(channel.id, !insert.on)}
    >
      {insert.on ? "Insert activado" : "Insert desactivado"}
    </button>
    {#if chosen}
      {#if clash}
        <p class="note" role="status">También lo usa {clash}.</p>
      {/if}
      <button onclick={openEffect}>Ajustar el efecto</button>
    {:else}
      <p class="muted-text">Elige un procesador para pasar {stripTitle(channel.id)} por él.</p>
    {/if}
  {:else}
    <p class="muted-text">{read ? "Sin respuesta" : "Leyendo…"}</p>
  {/if}
</div>

<style>
  .insert {
    display: grid;
    gap: 12px;
  }
  label {
    display: grid;
    gap: 4px;
  }
  select {
    width: 100%;
    min-width: 0;
  }
  .power[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
  }
  .note {
    padding: 8px 12px;
    background: var(--p2);
    border-radius: 7px;
    font-size: 14px;
  }
</style>
