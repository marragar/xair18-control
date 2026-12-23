<script lang="ts">
  // Spec 036: el catalogo de algoritmos, por familias, con buscador y
  // favoritos. Cargar uno pide confirmacion: sustituye a lo que suena.
  import { SvelteSet } from "svelte/reactivity";
  import { EFFECTS, FAMILIES, effectDrawing, familyOf } from "../effects";
  import { mixer } from "../stores/mixer.svelte";
  import { settings } from "../stores/settings.svelte";

  let { fx, current, onclose }: { fx: number; current: number; onclose: () => void } = $props();

  const ALL = "Todos";
  const FAVORITES = "Favoritos";

  let family = $state(ALL);
  let search = $state("");
  let asking = $state<number | null>(null);
  let dialog: HTMLDialogElement;

  const favorites = $derived(new SvelteSet(settings.values.favoriteFx));

  const filters = $derived([
    { name: ALL, count: EFFECTS.length },
    { name: FAVORITES, count: favorites.size },
    ...FAMILIES.map((f) => ({ name: f.name, count: f.types.length })),
  ]);

  const groups = $derived.by(() => {
    const query = search.trim().toLowerCase();
    if (query) {
      const types = EFFECTS.filter((e) =>
        `${e.name} ${familyOf(e.type)}`.toLowerCase().includes(query),
      ).map((e) => e.type);
      return [{ name: "Resultados", hint: "", types }];
    }
    if (family === FAVORITES) {
      return [{ name: FAVORITES, hint: "Los que marcas con la estrella", types: [...favorites] }];
    }
    return FAMILIES.filter((f) => family === ALL || f.name === family);
  });

  function choose(name: string): void {
    family = name;
    search = "";
  }

  function toggle(type: number): void {
    const next = favorites.has(type)
      ? settings.values.favoriteFx.filter((t) => t !== type)
      : [...settings.values.favoriteFx, type];
    settings.set("favoriteFx", next);
  }

  function pick(type: number): void {
    if (type === current) dialog.close();
    else asking = type;
  }

  function load(type: number): void {
    void mixer.setEffect(fx, type);
    dialog.close();
  }
</script>

<dialog
  aria-label={`Elegir el efecto de FX ${fx}`}
  {onclose}
  {@attach (node) => {
    dialog = node;
    node.showModal();
  }}
>
  <header>
    <h2>Elige el efecto de FX {fx}</h2>
    <button onclick={() => dialog.close()}>Cerrar</button>
  </header>

  {#if asking !== null}
    <div class="ask">
      <p>
        ¿Cargar <strong>{EFFECTS[asking].name}</strong> en FX {fx}? Sustituye a
        {EFFECTS[current].name}, y los ajustes que tuviera se pueden perder.
      </p>
      <div>
        <button class="primary" onclick={() => load(asking!)}>Sí, cargarlo</button>
        <button onclick={() => (asking = null)}>Cancelar</button>
      </div>
    </div>
  {:else}
    <input
      class="field"
      type="search"
      aria-label="Buscar efecto"
      placeholder="Buscar: hall, delay, guitar…"
      bind:value={search}
    />
    <div class="filters" role="group" aria-label="Familias">
      {#each filters as filter (filter.name)}
        <button
          aria-pressed={!search && family === filter.name}
          onclick={() => choose(filter.name)}
        >
          {filter.name} <span class="muted-text">{filter.count}</span>
        </button>
      {/each}
    </div>
    <div class="list">
      {#each groups as group (group.name)}
        <section>
          <h3>{group.name}</h3>
          {#if group.hint}<p class="muted-text">{group.hint}</p>{/if}
          <div class="cards">
            {#each group.types as type (type)}
              <div class="item">
                <button class="pick" aria-current={type === current} onclick={() => pick(type)}>
                  <svg viewBox="0 0 124 56" aria-hidden="true">
                    <path d={effectDrawing(type)} />
                  </svg>
                  <span>{EFFECTS[type].name}</span>
                  <small class="muted-text">{EFFECTS[type].params} parámetros</small>
                </button>
                <button
                  class="star"
                  aria-pressed={favorites.has(type)}
                  aria-label={`Favorito: ${EFFECTS[type].name}`}
                  onclick={() => toggle(type)}
                >
                  {favorites.has(type) ? "★" : "☆"}
                </button>
              </div>
            {/each}
          </div>
        </section>
      {/each}
      {#if groups.every((g) => g.types.length === 0)}
        <p class="muted-text">Aquí no hay ninguno todavía.</p>
      {/if}
    </div>
  {/if}
</dialog>

<style>
  dialog {
    width: min(760px, 100vw - 24px);
    height: min(640px, 100dvh - 24px);
    padding: 14px;
    background: var(--p);
    color: var(--tx);
    border: 1px solid var(--ln);
    border-radius: 10px;
  }
  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  dialog::backdrop {
    background: #000a;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  input {
    flex: none;
  }
  .filters {
    flex: none;
    display: flex;
    gap: 6px;
    overflow-x: auto;
  }
  .filters button {
    flex: none;
  }
  button[aria-pressed="true"]:not(.star) {
    background: var(--ac);
    color: var(--ink);
  }
  button[aria-pressed="true"]:not(.star) .muted-text {
    color: var(--ink);
  }
  .list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: grid;
    align-content: start;
    gap: 16px;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 8px;
    margin-top: 8px;
  }
  .item {
    position: relative;
  }
  .pick {
    display: grid;
    justify-items: start;
    align-content: start;
    gap: 2px;
    width: 100%;
    height: 100%;
    padding: 10px;
    text-align: left;
    border: 2px solid transparent;
  }
  .pick[aria-current="true"] {
    border-color: var(--ac);
  }
  svg {
    width: 100%;
    height: 44px;
    fill: none;
    stroke: var(--ac);
    stroke-width: 2;
    stroke-linecap: round;
  }
  .star {
    position: absolute;
    top: 4px;
    right: 4px;
    min-width: 36px;
    padding: 0;
    background: transparent;
    font-size: 19px;
    color: var(--mu);
  }
  .star[aria-pressed="true"] {
    color: var(--am);
  }
  .ask {
    display: grid;
    gap: 12px;
    padding: 12px;
    background: var(--p2);
    border-radius: 7px;
  }
  .ask div {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .ask .primary {
    background: var(--ac);
    color: var(--ink);
  }
  .ask button:not(.primary) {
    background: var(--p3);
  }
</style>
