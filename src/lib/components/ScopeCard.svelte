<script lang="ts">
  // Spec 045: que recupera una escena al cargarla.
  import { onMount } from "svelte";
  import { scenes } from "../stores/scenes.svelte";
  import { settings } from "../stores/settings.svelte";
  import type { ScopeItemId, ScopePresetId } from "../types";

  let { number }: { number: number } = $props();

  const LABELS: Record<ScopeItemId, { label: string; note?: string }> = {
    faders: { label: "Faders y panorama" },
    mutes: { label: "Mutes" },
    sends: { label: "Envíos a escuchas y efectos" },
    monitors: { label: "Salidas de escucha", note: "Volumen y sonido de los 6 buses" },
    eq: { label: "EQ" },
    dynamics: { label: "Gate y compresor" },
    effects: { label: "Efectos" },
    routing: { label: "Routing" },
    preamp: { label: "Ganancia, phantom y fuente" },
    config: { label: "Nombres y colores" },
  };
  const ORDER = Object.keys(LABELS) as ScopeItemId[];
  const TEXT = { on: "Sí", partial: "En parte", off: "No" };
  const PRESETS: { id: ScopePresetId; label: string }[] = [
    { id: "all", label: "Todo" },
    { id: "keepmonitors", label: "Sin tocar escuchas" },
    { id: "levels", label: "Solo niveles" },
  ];

  /** En el movil va plegada: la lista de escenas queda debajo. */
  let open = $state(false);

  onMount(() => void scenes.readScope(number));

  const read = $derived(scenes.scope?.number === number ? scenes.scope : null);
  const states = $derived(new Map(read?.value?.items.map((item) => [item.id, item.state])));
  const whole = $derived(
    !!read?.value && !read.value.hidden && read.value.items.every((item) => item.state === "on"),
  );
  const disabled = $derived(settings.values.concert || scenes.busy !== null);
</script>

<div class={["card", "scope", { open }]}>
  <div class="title">
    <h2>Qué recupera al cargar</h2>
    <button class="more" aria-expanded={open} onclick={() => (open = !open)}>
      {open ? "Ocultar" : read?.value ? (whole ? "Todo" : "En parte") : "Ver"}
    </button>
  </div>
  {#if read?.value}
    <div class="presets">
      {#each PRESETS as preset (preset.id)}
        <button {disabled} onclick={() => scenes.presetScope(number, preset.id)}>{preset.label}</button>
      {/each}
    </div>
    <ul>
      {#each ORDER as id (id)}
        {@const state = states.get(id) ?? "off"}
        <li>
          <span>
            {LABELS[id].label}
            {#if LABELS[id].note}<small class="muted-text">{LABELS[id].note}</small>{/if}
          </span>
          <button
            aria-label={LABELS[id].label}
            aria-pressed={state === "partial" ? "mixed" : state === "on"}
            {disabled}
            onclick={() => scenes.setScope(number, id, state !== "on")}
          >
            {TEXT[state]}
          </button>
        </li>
      {/each}
    </ul>
    {#if read.value.hidden}
      <p class="muted-text">
        Además, quedan fuera algunos canales o los ajustes generales de la mesa. «Todo» los vuelve
        a incluir.
      </p>
    {/if}
  {:else}
    <p class="muted-text" role="status">
      {read ? "La mesa no dice qué recupera esta escena." : "Leyendo…"}
    </p>
  {/if}
</div>

<style>
  .scope {
    display: grid;
    gap: 10px;
  }
  .title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .more {
    display: none;
    flex: none;
    min-height: 44px;
  }
  .presets {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .presets button {
    flex: 1 1 auto;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 8px 24px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  small {
    display: block;
  }
  li button {
    flex: none;
    min-width: 88px;
    min-height: 44px;
  }
  li button[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  li button[aria-pressed="mixed"] {
    box-shadow: inset 0 0 0 2px var(--am);
  }
  @media (max-width: 699.98px) {
    .more {
      display: block;
    }
    .scope:not(.open) > :not(.title) {
      display: none;
    }
  }
</style>
