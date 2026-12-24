<script lang="ts">
  // Specs 043 y 044: las escenas que guarda la mesa.
  import { onMount } from "svelte";
  import CopiesCard from "./CopiesCard.svelte";
  import ScopeCard from "./ScopeCard.svelte";
  import { nav } from "../stores/nav.svelte";
  import { scenes } from "../stores/scenes.svelte";
  import { settings } from "../stores/settings.svelte";

  /** Los que admite la mesa. */
  const MAX_NAME = 31;

  let asking = $state<"load" | "save" | "delete" | null>(null);
  /** Lo escrito para guardar; null = el nombre que ya tiene. */
  let typed = $state<string | null>(null);

  onMount(() => {
    if (!scenes.list) void scenes.loadList();
  });

  const scene = $derived(scenes.list?.find((s) => s.number === scenes.selected));
  const used = $derived(!!scene?.name.trim());
  const name = $derived((typed ?? scene?.name ?? "").trim());
  /** Si la mesa dice que no lo recupera todo. */
  const partial = $derived(
    scenes.scope?.number === scenes.selected &&
      !!scenes.scope.value &&
      (scenes.scope.value.hidden || scenes.scope.value.items.some((item) => item.state !== "on")),
  );

  function select(number: number): void {
    scenes.selected = number;
    asking = null;
    typed = null;
  }

  function load(): void {
    asking = null;
    void scenes.load(scenes.selected);
  }

  async function rename(): Promise<void> {
    // Si no ha salido bien, lo escrito se queda para repetirlo.
    if (await scenes.rename(scenes.selected, name)) typed = null;
  }

  function remove(): void {
    asking = null;
    typed = null;
    void scenes.remove(scenes.selected);
  }

  async function save(): Promise<void> {
    asking = null;
    if (await scenes.save(scenes.selected, name)) typed = null;
  }
</script>

<section class={["scenes", nav.scenesPlace]}>
  <div class="tabs" role="group" aria-label="Dónde están las escenas">
    <button aria-pressed={nav.scenesPlace === "mixer"} onclick={() => (nav.scenesPlace = "mixer")}>
      En la mesa
    </button>
    <button aria-pressed={nav.scenesPlace === "device"} onclick={() => (nav.scenesPlace = "device")}>
      En este dispositivo
    </button>
  </div>
  <div class="side">
    {#if scene}
      <div class="card detail">
        <h2>
          Escena {scene.number}{scene.name ? `: ${scene.name}` : " (vacía)"}
        </h2>
        {#if scenes.current?.number === scene.number}
          <p class="muted-text">Es la última que se ha cargado o guardado.</p>
        {/if}

        {#if asking === "load"}
          <div class="ask" role="alertdialog" aria-label="Confirmar la carga">
            <p>
              {partial
                ? `Cambiará solo lo que «${scene.name}» tiene marcado en «Qué recupera al cargar».`
                : `Toda la mesa pasará a estar como en «${scene.name}».`}
              Lo que cambie se pierde si no está guardado.
            </p>
            <div class="buttons">
              <button class="danger" onclick={load}>Cargar</button>
              <button onclick={() => (asking = null)}>No</button>
            </div>
          </div>
        {:else}
          <button
            class="primary"
            disabled={!used || settings.values.concert || scenes.busy !== null}
            onclick={() => (settings.values.confirmScene ? (asking = "load") : load())}
          >
            {scenes.busy === "load" ? "Cargando…" : "Cargar escena"}
          </button>
        {/if}

        <label>
          Nombre
          <input
            class="field"
            maxlength={MAX_NAME}
            autocomplete="off"
            spellcheck="false"
            value={typed ?? scene.name}
            oninput={(e) => (typed = e.currentTarget.value)}
          />
        </label>
        {#if used && name && name !== scene.name}
          <button disabled={settings.values.concert || scenes.busy !== null} onclick={rename}>Renombrar</button>
        {/if}
        {#if asking === "save"}
          <div class="ask" role="alertdialog" aria-label="Confirmar el guardado">
            <p>
              {used
                ? `Se perderá lo que hay en «${scene.name}».`
                : `Se guardará en el hueco ${scene.number}, que está vacío.`}
            </p>
            <div class="buttons">
              <button class="danger" onclick={save}>Guardar «{name}»</button>
              <button onclick={() => (asking = null)}>No</button>
            </div>
          </div>
        {:else}
          <button disabled={!name || settings.values.concert || scenes.busy !== null} onclick={() => (asking = "save")}>
            {scenes.busy === "save" ? "Guardando…" : "Guardar aquí lo que suena"}
          </button>
        {/if}
        {#if asking === "delete"}
          <div class="ask" role="alertdialog" aria-label="Confirmar el borrado">
            <p>Se borrará «{scene.name}» de la mesa. No se puede deshacer.</p>
            <div class="buttons">
              <button class="danger" onclick={remove}>Borrar</button>
              <button onclick={() => (asking = null)}>No</button>
            </div>
          </div>
        {:else if used}
          <button disabled={settings.values.concert || scenes.busy !== null} onclick={() => (asking = "delete")}>
            Borrar escena
          </button>
        {/if}
      </div>
    {/if}
    {#if scene && used}
      {#key scene.number}
        <ScopeCard number={scene.number} />
      {/key}
    {/if}
    <CopiesCard />
  </div>

  <div class="card list">
    <div class="title">
      <h2>Escenas de la mesa</h2>
      <button disabled={scenes.busy !== null} onclick={() => scenes.loadList()}>
        {scenes.busy === "list" ? "Leyendo…" : "Volver a leer"}
      </button>
    </div>
    {#if scenes.list}
      <ol>
        {#each scenes.list as s (s.number)}
          <li>
            <button
              class={["scene", { empty: !s.name.trim() }]}
              aria-pressed={s.number === scenes.selected}
              onclick={() => select(s.number)}
            >
              <span class="mono">{String(s.number).padStart(2, "0")}</span>
              <span class="name">{s.name.trim() || "Vacía"}</span>
              {#if scenes.current?.number === s.number}<span class="now">Actual</span>{/if}
            </button>
          </li>
        {/each}
      </ol>
    {:else}
      <p class="muted-text">
        {scenes.busy === "list" ? "Leyendo las escenas de la mesa…" : "No se han podido leer."}
      </p>
    {/if}
  </div>
</section>

<style>
  .scenes {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(280px, 380px);
    grid-template-rows: minmax(0, 1fr);
    gap: 10px;
    min-height: 0;
  }
  .tabs {
    display: none;
  }
  /* Cada columna se desplaza sola: el detalle no se pierde al bajar por la lista. */
  .side {
    grid-column: 2;
    display: grid;
    align-content: start;
    gap: 10px;
    overflow-y: auto;
  }
  .detail {
    display: grid;
    gap: 12px;
  }
  .list {
    grid-column: 1;
    grid-row: 1;
    overflow-y: auto;
  }
  h2 {
    overflow-wrap: anywhere;
  }
  .title,
  .buttons {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .title {
    justify-content: space-between;
    margin-bottom: 10px;
  }
  ol {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .scene {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 44px;
    text-align: left;
  }
  .scene[aria-pressed="true"] {
    box-shadow: inset 0 0 0 2px var(--ac);
  }
  .name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .empty .name {
    color: var(--mu);
  }
  .now {
    padding: 1px 6px;
    border-radius: 4px;
    background: var(--ac);
    color: var(--ink);
    font-size: 13px;
    font-weight: 600;
  }
  label {
    display: grid;
    gap: 4px;
  }
  .ask {
    display: grid;
    gap: 10px;
    padding: 12px;
    border-left: 4px solid var(--am);
    border-radius: 8px;
    background: var(--p2);
  }
  .ask button:not(.danger) {
    background: var(--p3);
  }
  @media (max-width: 699.98px) {
    .scenes {
      display: flex;
      flex-direction: column;
      align-items: stretch;
      overflow-y: auto;
    }
    .side {
      display: contents;
    }
    .tabs {
      display: flex;
      gap: 6px;
    }
    .tabs button {
      flex: 1;
    }
    .tabs button[aria-pressed="true"] {
      background: var(--ac);
      color: var(--ink);
    }
    .mixer :global(.copies),
    .device .detail,
    .device .list {
      display: none;
    }
    .detail {
      position: sticky;
      top: 0;
      z-index: 1;
      box-shadow: 0 6px 12px #0008;
    }
    .scenes > *,
    .side > :global(*) {
      flex: none;
    }
    .list {
      overflow: visible;
    }
  }
</style>
