<script lang="ts">
  // Spec 047: "Escuchas". Se elige el bus y se ajusta lo que se oye en el.
  import { STRIP_COLORS } from "../colors";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { BUS_NUMBERS, defaultName, linkedPair } from "../strips";
  import MonitorMix from "./MonitorMix.svelte";

  const buses = $derived(
    BUS_NUMBERS.map((number) => {
      const strip = mixer.strip(`bus${number}`);
      return {
        number,
        name: strip?.name || defaultName(`bus${number}`),
        hue: (STRIP_COLORS[strip?.color ?? 0] ?? STRIP_COLORS[0]).hue,
        linked: strip?.linked ? linkedPair(`bus${number}`) : null,
      };
    }),
  );
</script>

<section class="monitors">
  <div class="card list">
    <h2>¿De quién?</h2>
    <div class="buses" role="group" aria-label="Escucha">
      {#each buses as bus (bus.number)}
        <button aria-pressed={nav.monitorBus === bus.number} onclick={() => (nav.monitorBus = bus.number)}>
          <span class="dot" style:background={bus.hue} aria-hidden="true"></span>
          <span class="name">
            {bus.name}
            {#if bus.linked}<small>Enlazado {bus.linked}</small>{/if}
          </span>
          <span class="mono number">B{bus.number}</span>
        </button>
      {/each}
    </div>
  </div>

  <div class="body">
    {#key nav.monitorBus}
      <MonitorMix bus={nav.monitorBus} />
    {/key}
  </div>
</section>

<style>
  .monitors {
    flex: 1;
    display: flex;
    gap: 10px;
    min-height: 0;
  }
  .list {
    flex: none;
    width: 220px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-height: 0;
    overflow-y: auto;
  }
  .buses {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .buses button {
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 52px;
    text-align: left;
  }
  .buses button[aria-pressed="true"] {
    background: var(--p3);
    box-shadow: inset 0 0 0 2px var(--ac);
  }
  .dot {
    flex: none;
    width: 14px;
    height: 14px;
    border-radius: 4px;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    display: block;
    color: var(--mu);
    font-size: 12px;
  }
  .number {
    color: var(--mu);
    font-size: 13px;
  }
  .body {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .body > :global(*) {
    flex: 1;
  }

  /* En estrecho los buses van arriba, en una fila que se desliza. */
  @media (max-width: 699.98px) {
    .monitors {
      flex-direction: column;
      gap: 8px;
    }
    .list {
      width: auto;
      padding: 0;
      background: none;
      overflow-x: auto;
    }
    h2 {
      display: none;
    }
    .buses {
      flex-direction: row;
    }
    .buses button {
      min-height: 44px;
    }
    .name {
      flex: none;
      max-width: 110px;
    }
    small,
    .number {
      display: none;
    }
  }
</style>
