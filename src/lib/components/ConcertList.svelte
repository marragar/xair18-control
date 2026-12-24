<script lang="ts">
  // Spec 081: las canciones del concierto y su escena.
  import { onMount } from "svelte";
  import { scenes } from "../stores/scenes.svelte";
  import { setlist, type Song } from "../stores/setlist.svelte";
  import { settings } from "../stores/settings.svelte";

  const MAX_NAME = 60;

  let editing = $state(false);
  /** La cancion pendiente de confirmar, y desde donde se ha pedido. */
  let asking = $state<{ id: number; from: "next" | "list" } | null>(null);
  let name = $state("");
  let chosen = $state<number | null>(null);

  onMount(() => {
    if (!scenes.list) void scenes.loadList();
  });

  /** Los huecos con escena. */
  const used = $derived(scenes.list?.filter((s) => s.name.trim()) ?? []);
  const adding = $derived(used.find((s) => s.number === chosen)?.number ?? used[0]?.number);
  const next = $derived(setlist.next);

  /** Sin la lista leida no se sabe: se deja que conteste la mesa. */
  const missing = (song: Song) => !!scenes.list && !used.some((s) => s.number === song.scene);
  const sceneText = (number: number) => {
    const scene = scenes.list?.find((s) => s.number === number);
    return `Escena ${number}${scene?.name.trim() ? ` · ${scene.name}` : ""}`;
  };

  function play(song: Song, from: "next" | "list"): void {
    const loads = scenes.current?.number !== song.scene;
    if (loads && settings.values.confirmScene && asking?.id !== song.id) {
      asking = { id: song.id, from };
      return;
    }
    asking = null;
    void setlist.play(song);
  }

  function add(event: SubmitEvent): void {
    event.preventDefault();
    if (!name.trim() || !adding) return;
    setlist.add(name.trim(), adding);
    name = "";
  }
</script>

{#snippet confirm(song: Song, from: "next" | "list")}
  <div class="ask" role="alertdialog" aria-label="Confirmar la carga">
    <p>Cargar la escena {song.scene} para «{song.name}». Cambia el sonido al momento.</p>
    <div class="buttons">
      <button class="primary" disabled={scenes.busy !== null} onclick={() => play(song, from)}>Cargar</button>
      <button onclick={() => (asking = null)}>No</button>
    </div>
  </div>
{/snippet}

<div class="card concert">
  <div class="title">
    <h2>Lista del concierto</h2>
    <button
      aria-pressed={editing}
      onclick={() => {
        editing = !editing;
        asking = null;
      }}
    >
      {editing ? "Listo" : "Editar"}
    </button>
  </div>

  {#if !editing && setlist.songs.length}
    <div class="coming">
      {#if next}
        <p class="muted-text">Ahora viene</p>
        <p class="song">{next.name}</p>
        {#if missing(next)}
          <p class="problem">Su escena ({next.scene}) está vacía.</p>
        {/if}
        {#if asking?.id === next.id && asking.from === "next"}
          {@render confirm(next, "next")}
        {:else}
          <button
            class="primary big"
            disabled={scenes.busy !== null || missing(next)}
            onclick={() => play(next, "next")}
          >
            {scenes.busy === "load" ? "Cargando…" : "Siguiente canción"}
          </button>
        {/if}
      {:else}
        <p class="muted-text">Has llegado al final de la lista.</p>
      {/if}
    </div>
  {/if}

  {#if !setlist.songs.length && !editing}
    <p class="muted-text">Aún no hay canciones. Pulsa «Editar» para añadirlas.</p>
  {/if}

  <ol>
    {#each setlist.songs as song, i (song.id)}
      <li>
        {#if editing}
          <div class="edit">
            <span class="mono">{i + 1}</span>
            <input
              class="field"
              aria-label={`Nombre de la canción ${i + 1}`}
              maxlength={MAX_NAME}
              autocomplete="off"
              value={song.name}
              onchange={(e) => {
                const typed = e.currentTarget.value.trim();
                if (typed) setlist.update(song.id, { name: typed });
                else e.currentTarget.value = song.name;
              }}
            />
            <select
              class="field"
              aria-label={`Escena de ${song.name}`}
              value={song.scene}
              onchange={(e) => setlist.update(song.id, { scene: Number(e.currentTarget.value) })}
            >
              {#if !used.some((s) => s.number === song.scene)}
                <option value={song.scene}>{sceneText(song.scene)}</option>
              {/if}
              {#each used as scene (scene.number)}
                <option value={scene.number}>{sceneText(scene.number)}</option>
              {/each}
            </select>
            <div class="buttons">
              <button aria-label={`Subir ${song.name}`} disabled={i === 0} onclick={() => setlist.move(song.id, -1)}>↑</button>
              <button
                aria-label={`Bajar ${song.name}`}
                disabled={i === setlist.songs.length - 1}
                onclick={() => setlist.move(song.id, 1)}
              >
                ↓
              </button>
              <button aria-label={`Quitar ${song.name}`} onclick={() => setlist.remove(song.id)}>Quitar</button>
            </div>
          </div>
        {:else}
          <button
            class="row"
            aria-current={setlist.playing === song.id ? "step" : undefined}
            disabled={scenes.busy !== null || missing(song)}
            onclick={() => play(song, "list")}
          >
            <span class="mono">{i + 1}</span>
            <span class="name">{song.name}</span>
            <span class="scene">{missing(song) ? `Escena ${song.scene}, vacía` : sceneText(song.scene)}</span>
          </button>
          {#if asking?.id === song.id && asking.from === "list"}
            {@render confirm(song, "list")}
          {/if}
        {/if}
      </li>
    {/each}
  </ol>

  {#if editing}
    {#if used.length}
      <form class="edit" onsubmit={add}>
        <input
          class="field"
          aria-label="Canción nueva"
          placeholder="Canción nueva"
          maxlength={MAX_NAME}
          autocomplete="off"
          bind:value={name}
        />
        <select class="field" aria-label="Escena de la canción nueva" bind:value={() => adding, (v) => (chosen = v ?? null)}>
          {#each used as scene (scene.number)}
            <option value={scene.number}>{sceneText(scene.number)}</option>
          {/each}
        </select>
        <button class="primary" disabled={!name.trim()}>Añadir</button>
      </form>
    {:else}
      <p class="muted-text">
        {scenes.list
          ? "Para añadir canciones, guarda antes alguna escena en «Escenas»."
          : "Leyendo las escenas de la mesa…"}
      </p>
    {/if}
  {/if}
</div>

<style>
  .concert {
    display: grid;
    gap: 12px;
  }
  .title,
  .buttons {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .title {
    justify-content: space-between;
  }
  .coming {
    display: grid;
    gap: 6px;
  }
  .song {
    font-size: 24px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .big {
    min-height: 56px;
    font-size: 19px;
  }
  ol {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 12px;
    width: 100%;
    min-height: 54px;
    padding-block: 6px;
    text-align: left;
  }
  .row[aria-current] {
    box-shadow: inset 0 0 0 2px var(--ac);
  }
  .name {
    flex: 1 1 140px;
    overflow-wrap: anywhere;
  }
  .scene {
    color: var(--mu);
    font-size: 14px;
    overflow-wrap: anywhere;
  }
  .edit {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .edit input {
    flex: 2 1 160px;
    width: auto;
    min-width: 0;
  }
  .edit select {
    flex: 1 1 150px;
    width: auto;
    min-width: 0;
  }
  .edit button {
    min-width: 44px;
    min-height: 44px;
  }
  .ask {
    display: grid;
    gap: 10px;
    margin-top: 6px;
    padding: 12px;
    border-left: 4px solid var(--am);
    border-radius: 8px;
    background: var(--p2);
  }
  .ask button:not(.primary) {
    background: var(--p3);
  }
  .problem {
    padding-left: 10px;
    border-left: 4px solid var(--am);
  }
</style>
