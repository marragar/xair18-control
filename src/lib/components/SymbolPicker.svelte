<script lang="ts">
  // Spec 103: elegir el simbolo de una tira.
  import { chooseSymbol, symbolChoice } from "../stores/symbols";
  import { guessSymbol, SYMBOL_IDS, SYMBOLS } from "../symbols";
  import type { ChannelState } from "../types";
  import Icon from "./Icon.svelte";

  let { channel }: { channel: ChannelState } = $props();

  const choice = $derived(symbolChoice(channel.id));
  const guess = $derived(guessSymbol(channel.name));
</script>

<div class="card picker" role="group" aria-label="Símbolo">
  <div class="top">
    <button aria-pressed={choice === "auto"} onclick={() => chooseSymbol(channel.id, "auto")}>
      Según el nombre{guess ? ` (${SYMBOLS[guess].title})` : ""}
    </button>
    <button aria-pressed={choice === "none"} onclick={() => chooseSymbol(channel.id, "none")}>
      Ninguno
    </button>
  </div>
  <div class="grid">
    {#each SYMBOL_IDS as id (id)}
      <button
        class="symbol"
        aria-pressed={choice === id}
        onclick={() => chooseSymbol(channel.id, id)}
      >
        <Icon path={SYMBOLS[id].icon} />
        {SYMBOLS[id].title}
      </button>
    {/each}
  </div>
  <p class="muted-text">
    Según el nombre, todos los dispositivos ven el mismo. Lo que elijas aquí solo se ve en este.
  </p>
</div>

<style>
  .picker {
    display: grid;
    gap: 10px;
    max-height: 60vh;
    overflow-y: auto;
  }
  .top {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
    gap: 6px;
  }
  .symbol {
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 4px;
    min-height: 66px;
    padding: 6px;
    font-size: 14px;
    line-height: 1.1;
  }
  button[aria-pressed="true"],
  button[aria-pressed="true"]:hover:not(:disabled) {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
</style>
