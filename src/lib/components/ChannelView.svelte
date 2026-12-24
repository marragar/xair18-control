<script lang="ts">
  // Spec 021: detalle de una tira. Cabecera con el canal, su nombre y color
  // (spec 012) y las pestanas de sus bloques.
  import { MediaQuery } from "svelte/reactivity";
  import { STRIP_COLORS } from "../colors";
  import { mixer } from "../stores/mixer.svelte";
  import { symbolOf } from "../stores/symbols";
  import { SYMBOLS } from "../symbols";
  import { nav } from "../stores/nav.svelte";
  import { settings } from "../stores/settings.svelte";
  import { BLOCK_TITLES, defaultName, hasSends, stripBlocks, stripLabel, stripTitle } from "../strips";
  import type { BlockId } from "../strips";
  import Icon from "./Icon.svelte";
  import ChannelStrip from "./ChannelStrip.svelte";
  import CompCard from "./CompCard.svelte";
  import EqCard from "./EqCard.svelte";
  import GateCard from "./GateCard.svelte";
  import InsertCard from "./InsertCard.svelte";
  import PreampCard from "./PreampCard.svelte";
  import PresetBar from "./PresetBar.svelte";
  import SendsCard from "./SendsCard.svelte";
  import SymbolPicker from "./SymbolPicker.svelte";

  const narrow = new MediaQuery("max-width: 699.98px");
  /** Panel abierto bajo la cabecera. */
  let panel = $state<"color" | "symbol" | null>(null);

  const channel = $derived(mixer.strip(nav.selected) ?? mixer.channels[0]);
  const symbol = $derived(channel ? symbolOf(channel) : null);
  // En estrecho no hay vista general: se ve un bloque cada vez.
  const tabs = $derived<BlockId[]>(
    channel ? [...(narrow.current ? [] : (["general"] as const)), ...stripBlocks(channel.id)] : [],
  );
  const block = $derived(tabs.includes(nav.block) ? nav.block : tabs[0]);

  function toggle(which: "color" | "symbol"): void {
    panel = panel === which ? null : which;
  }

  function step(by: number): void {
    const ids = mixer.channels.map((c) => c.id);
    const at = ids.indexOf(channel.id);
    nav.selected = ids[(at + by + ids.length) % ids.length];
  }
</script>

{#snippet card(id: BlockId)}
  {#if id === "preamp"}
    <PreampCard {channel} />
  {:else if id === "gate"}
    <GateCard {channel} />
  {:else if id === "comp" && channel.id.startsWith("ch")}
    <CompCard {channel} />
  {:else if id === "eq" && hasSends(channel.id)}
    <!-- Las tiras con envios son las que tienen el EQ de 4 bandas. -->
    <EqCard {channel} />
  {:else if id === "insert"}
    <InsertCard {channel} />
  {:else if id === "sends"}
    <SendsCard {channel} />
  {:else}
    <div class="card pending">
      <h2>{BLOCK_TITLES[id]}</h2>
      <p class="muted-text">Todavía no disponible.</p>
    </div>
  {/if}
{/snippet}

{#if channel}
  <section class="channel">
    {#if settings.values.concert}
      <p class="concert" role="status">
        Modo concierto: aquí puedes mirar, pero no cambiar nada salvo faders, mutes, solos y envíos.
      </p>
    {/if}
    <div class="bar">
      <div class="who">
        <button class="step" aria-label="Canal anterior" onclick={() => step(-1)}>‹</button>
        <select
          class="field"
          aria-label="Canal"
          value={channel.id}
          onchange={(e) => (nav.selected = e.currentTarget.value)}
        >
          {#each mixer.channels as c (c.id)}
            <option value={c.id}>{stripLabel(c.id)} {c.name || defaultName(c.id)}</option>
          {/each}
        </select>
        <button class="step" aria-label="Canal siguiente" onclick={() => step(1)}>›</button>
      </div>

      {#key channel.id}
        <input
          class="field name"
          aria-label="Nombre"
          maxlength="12"
          autocomplete="off"
          disabled={settings.values.concert}
          spellcheck="false"
          placeholder={defaultName(channel.id) || stripTitle(channel.id)}
          value={channel.name}
          onchange={(e) => mixer.setName(channel.id, e.currentTarget.value)}
          onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
        />
      {/key}

      <button
        class="paint"
        aria-expanded={panel === "color" && !settings.values.concert}
        disabled={settings.values.concert}
        onclick={() => toggle("color")}
        style:--hue={(STRIP_COLORS[channel.color] ?? STRIP_COLORS[0]).hue}
      >
        <span class="swatch" aria-hidden="true"></span>
        Color
      </button>
      <button
        class="paint"
        aria-expanded={panel === "symbol"}
        aria-label="Símbolo"
        onclick={() => toggle("symbol")}
      >
        {#if symbol}<Icon path={SYMBOLS[symbol].icon} />{/if}
        {#if !narrow.current || !symbol}Símbolo{/if}
      </button>

      <div class="segmented tabs" role="group" aria-label="Bloques del canal">
        {#each tabs as id (id)}
          <button aria-pressed={block === id} onclick={() => (nav.block = id)}>
            {BLOCK_TITLES[id]}
          </button>
        {/each}
      </div>
    </div>

    {#if panel === "symbol"}
      <SymbolPicker {channel} />
    {:else if panel === "color" && !settings.values.concert}
      <div class="colors" role="group" aria-label="Color">
        {#each STRIP_COLORS as color (color.index)}
          <button
            class={["color", { inverted: color.inverted }]}
            style:--hue={color.hue}
            aria-label={`Color ${color.label}`}
            aria-pressed={channel.color === color.index}
            title={color.label}
            onclick={() => mixer.setColor(channel.id, color.index)}
          ></button>
        {/each}
      </div>
    {/if}

    {#if hasSends(channel.id) && block !== "sends"}
      {#key channel.id}
        <PresetBar {channel} {block} />
      {/key}
    {/if}

    <div class="body">
      {#if !narrow.current}
        <div class="side">
          <ChannelStrip {channel} />
        </div>
      {/if}
      {#key channel.id}
        {#if block === "general"}
          <div class="blocks">
            {#each stripBlocks(channel.id) as id (id)}
              {@render card(id)}
            {/each}
          </div>
        {:else}
          <div class="single">
            {@render card(block)}
          </div>
        {/if}
      {/key}
    </div>
  </section>
{/if}

<style>
  .concert {
    padding: 8px 12px;
    background: var(--p2);
    border-radius: 7px;
    font-size: 14px;
  }
  .channel {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
  }
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .who {
    display: flex;
    gap: 6px;
    min-width: 0;
  }
  select {
    width: 150px;
  }
  .step {
    flex: none;
    width: 44px;
    font-size: 20px;
  }
  .name {
    width: 170px;
    font-size: 19px;
    font-weight: 600;
  }
  .paint {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .swatch {
    width: 18px;
    height: 18px;
    border-radius: 5px;
    background: var(--hue);
    box-shadow: inset 0 0 0 1px var(--ln);
  }
  .tabs {
    margin-left: auto;
    max-width: 100%;
    overflow-x: auto;
  }
  .colors {
    display: grid;
    grid-template-columns: repeat(8, 36px);
    gap: 6px;
  }
  .color {
    width: 36px;
    height: 36px;
    padding: 0;
    border: 3px solid var(--p);
    background: var(--hue);
    /* Para que el blanco se distinga en el tema Dia. */
    box-shadow: inset 0 0 0 1px var(--ln);
  }
  .color:hover:not(:disabled) {
    background: var(--hue);
    filter: brightness(1.15);
  }
  .color.inverted,
  .color.inverted:hover:not(:disabled) {
    background: var(--ch-inv-bg);
    box-shadow: inset 0 0 0 3px var(--hue);
  }
  .color[aria-pressed="true"] {
    outline: 2px solid var(--tx);
    outline-offset: 1px;
  }
  .body {
    flex: 1;
    display: flex;
    gap: 10px;
    min-height: 0;
  }
  .side {
    flex: none;
    display: flex;
    width: 116px;
  }
  .side > :global(.strip) {
    flex: 1;
  }
  .blocks,
  .single {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    display: grid;
    gap: 10px;
    align-content: start;
  }
  .blocks {
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    align-items: start;
  }
  .single {
    grid-template-columns: minmax(0, 1fr);
  }
  .pending {
    display: grid;
    gap: 6px;
  }
  @media (max-width: 699.98px) {
    .who {
      flex: 1 0 100%;
    }
    select {
      flex: 1;
      width: auto;
      min-width: 0;
    }
    .name {
      flex: 1;
      width: auto;
      min-width: 0;
    }
    .tabs {
      flex: 1 0 100%;
      margin-left: 0;
    }
    .colors {
      grid-template-columns: repeat(4, 44px);
    }
    .color {
      width: 44px;
      height: 44px;
    }
  }
</style>
