<script lang="ts">
  // Spec 036: los cuatro procesadores, que algoritmo tiene cada uno, quien le
  // manda y cuanto vuelve a la mezcla. Spec 037: sus parametros.
  import { untrack } from "svelte";
  import { EFFECTS, familyOf } from "../effects";
  import { formatDb } from "../fader";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { settings } from "../stores/settings.svelte";
  import { FX_NUMBERS } from "../strips";
  import EffectArt from "./EffectArt.svelte";
  import EffectCatalog from "./EffectCatalog.svelte";
  import EffectMix from "./EffectMix.svelte";
  import EffectParams from "./EffectParams.svelte";
  import EffectSheet from "./EffectSheet.svelte";

  let read = $state(false);
  let catalog = $state(false);

  const effect = $derived(mixer.effects[nav.processor]);
  const loaded = $derived(effect === undefined ? undefined : EFFECTS[effect]);
  const missing = $derived(read ? "Sin respuesta" : "Leyendo…");

  untrack(() => void mixer.loadEffects().then(() => (read = true)));
</script>

<section class="effects">
  {#if settings.values.concert}
    <p class="concert" role="status">
      Modo concierto: puedes mover envíos y vueltas, pero no cambiar de efecto.
    </p>
  {/if}

  <div class="racks" role="group" aria-label="Procesadores">
    {#each FX_NUMBERS as fx (fx)}
      {@const type = mixer.effects[fx]}
      <button class="rack" aria-pressed={nav.processor === fx} onclick={() => (nav.processor = fx)}>
        <span class="head">
          <span class="mono">FX {fx}</span>
          <span class="mono">{formatDb(mixer.strip(`fx${fx}`)?.db ?? null)} dB</span>
        </span>
        <strong>{type === undefined ? missing : EFFECTS[type].name}</strong>
      </button>
    {/each}
  </div>

  <div class="columns">
    <div class="card current">
      {#if loaded}
        <div class="art"><EffectArt type={loaded.type} /></div>
        <div class="title">
          <h2>{loaded.name}</h2>
          <p class="muted-text">FX {nav.processor}, {familyOf(loaded.type)}</p>
        </div>
        <button class="primary" disabled={settings.values.concert} onclick={() => (catalog = true)}>
          Cambiar efecto
        </button>
        <details class="about">
          <summary>Qué es este efecto</summary>
          <EffectSheet type={loaded.type} />
        </details>
        <div class="note">
          {#key `${nav.processor}:${loaded.type}`}
            <EffectParams fx={nav.processor} effect={loaded.type} />
          {/key}
        </div>
      {:else}
        <p class="muted-text">{missing}</p>
      {/if}
    </div>

    {#key nav.processor}
      <EffectMix fx={nav.processor} />
    {/key}
  </div>
</section>

{#if catalog && effect !== undefined}
  <EffectCatalog fx={nav.processor} current={effect} onclose={() => (catalog = false)} />
{/if}

<style>
  .effects {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
    overflow-y: auto;
  }
  .effects > * {
    flex: none;
  }
  .concert {
    padding: 8px 12px;
    background: var(--p2);
    border-radius: 7px;
    font-size: 14px;
  }
  .racks {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 10px;
  }
  .rack {
    display: grid;
    gap: 4px;
    padding: 10px 12px;
    text-align: left;
    background: var(--p);
    border: 2px solid transparent;
  }
  .rack[aria-pressed="true"] {
    border-color: var(--ac);
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 8px;
    font-size: 14px;
    color: var(--mu);
  }
  .rack strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .columns {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 340px);
    align-items: start;
    gap: 10px;
  }
  .current {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
  }
  .title {
    flex: 1;
    min-width: 140px;
  }
  .art {
    width: 160px;
    max-width: 100%;
  }
  summary {
    display: flex;
    align-items: center;
    min-height: 44px;
    cursor: pointer;
  }
  summary::before {
    content: "▸";
    margin-right: 8px;
  }
  details[open] summary::before {
    content: "▾";
  }
  .primary {
    background: var(--ac);
    color: var(--ink);
  }
  .primary:hover:not(:disabled) {
    background: var(--ac);
    filter: brightness(1.1);
  }
  .about {
    flex: 1 0 100%;
    min-width: 0;
  }
  .note {
    display: grid;
    flex: 1 0 100%;
    gap: 12px;
    min-width: 0;
  }
  @media (max-width: 899.98px) {
    .columns {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @media (max-width: 699.98px) {
    .racks {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 8px;
    }
  }
</style>
