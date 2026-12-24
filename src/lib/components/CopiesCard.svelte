<script lang="ts">
  // Spec 046: copias de la mesa en archivos.
  import { onMount } from "svelte";
  import { copies } from "../stores/copies.svelte";
  import { scenes } from "../stores/scenes.svelte";
  import { CHOICES, settings } from "../stores/settings.svelte";
  import { stripTitle } from "../strips";

  const MAX_NAME = 60;
  const date = new Intl.DateTimeFormat("es", { dateStyle: "medium", timeStyle: "short" });

  let name = $state("");
  let replacing = $state(false);
  let picker: HTMLInputElement;
  /** Cuantas se ven sin pedir mas: las automaticas se acumulan. */
  const SHOWN = 6;
  let all = $state(false);

  const trimmed = $derived(name.trim());
  const busy = $derived(scenes.busy !== null);
  /** A mano y automaticas, la mas nueva arriba. */
  const files = $derived(
    [
      ...(copies.list?.files.map((f) => ({ ...f, auto: false })) ?? []),
      ...(copies.list?.auto.map((f) => ({ ...f, auto: true })) ?? []),
    ].sort((a, b) => b.modified - a.modified),
  );

  onMount(() => void copies.loadList());

  async function save(overwrite: boolean): Promise<void> {
    if (!overwrite && copies.exists(trimmed)) {
      replacing = true;
      return;
    }
    replacing = false;
    if (await copies.save(trimmed, overwrite)) name = "";
  }

  function pick(): void {
    const file = picker.files?.[0];
    // Para poder elegir otra vez el mismo.
    picker.value = "";
    if (file) void copies.openFile(file);
  }
</script>

<div class="card copies">
  <h2>Copias en este dispositivo</h2>
  <p class="muted-text">
    Guardan en un archivo las tiras, los envíos, el previo, el procesado, los efectos, los enlaces
    estéreo y el routing.
  </p>

  <div class="every">
    <span>Guardar sola cada</span>
    <div class="segmented" role="group" aria-label="Guardar sola cada">
      {#each CHOICES.autoCopy as [value, text] (value)}
        <button aria-pressed={settings.values.autoCopy === value} onclick={() => settings.set("autoCopy", value)}>
          {text}
        </button>
      {/each}
    </div>
  </div>
  {#if copies.autoProblem}<p class="problem" role="alert">{copies.autoProblem}</p>{/if}

  <form
    onsubmit={(e) => {
      e.preventDefault();
      if (trimmed && !busy) void save(false);
    }}
  >
    <input
      class="field"
      aria-label="Nombre de la copia"
      placeholder="Nombre de la copia"
      maxlength={MAX_NAME}
      autocomplete="off"
      spellcheck="false"
      bind:value={name}
      oninput={() => (replacing = false)}
    />
    <button disabled={!trimmed || busy}>
      {scenes.busy === "backup" ? "Leyendo la mesa…" : "Guardar copia"}
    </button>
  </form>
  {#if replacing}
    <div class="ask" role="alertdialog" aria-label="Confirmar la sustitución">
      <p>Ya hay una copia «{trimmed}». Se perderá lo que tiene.</p>
      <div class="buttons">
        <button class="danger" disabled={busy} onclick={() => save(true)}>Sustituir</button>
        <button onclick={() => (replacing = false)}>No</button>
      </div>
    </div>
  {/if}

  {#if copies.opened}
    <div class="ask" role="alertdialog" aria-label="Confirmar la copia">
      <p>
        La mesa pasará a estar como en «{copies.opened.name}» ({copies.opened.strips}
        {copies.opened.strips === 1 ? "tira" : "tiras"}). Lo que suena ahora se pierde si no está guardado.
      </p>
      {#if copies.opened.effects || copies.opened.routes}
        <p>Cambiará también los efectos y qué sale por cada salida: baja altavoces y auriculares.</p>
      {:else}
        <p>Es una copia antigua: no lleva efectos ni routing, y no los toca.</p>
      {/if}
      {#if copies.opened.phantom.length}
        <p>
          <strong>Con 48 V encendidos:</strong>
          {copies.opened.phantom.map(stripTitle).join(", ")}.
        </p>
      {/if}
      <div class="buttons">
        <button class="danger" disabled={busy || settings.values.concert} onclick={() => copies.apply()}>Poner en la mesa</button>
        <button onclick={() => copies.close()}>No</button>
      </div>
    </div>
  {/if}

  <p class="status" role="status">
    {scenes.busy === "restore" ? "Poniendo la copia en la mesa…" : copies.result}
  </p>
  {#if copies.problem}<p class="problem" role="alert">{copies.problem}</p>{/if}

  {#if files.length}
    <ul>
      {#each all ? files : files.slice(0, SHOWN) as file (`${file.auto}:${file.name}`)}
        {@const when = file.modified ? date.format(file.modified) : ""}
        <li>
          <button
            disabled={busy}
            onclick={() => copies.open(file.name, file.auto, file.auto ? `Automática, ${when}` : file.name)}
          >
            <span class="name">{file.auto ? "Automática" : file.name}</span>
            {#if when}<span class="muted-text">{when}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
    {#if files.length > SHOWN}
      <button aria-expanded={all} onclick={() => (all = !all)}>
        {all ? "Ver menos" : `Ver todas (${files.length})`}
      </button>
    {/if}
  {:else if copies.list}
    <p class="muted-text">Todavía no hay ninguna.</p>
  {/if}

  <input
    bind:this={picker}
    type="file"
    accept=".json,application/json"
    hidden
    aria-label="Archivo de copia"
    onchange={pick}
  />
  <button disabled={busy} onclick={() => picker.click()}>Abrir otro archivo…</button>
  {#if copies.list}<p class="muted-text folder">Se guardan en {copies.list.folder}</p>{/if}
</div>

<style>
  .copies {
    display: grid;
    gap: 10px;
  }
  form,
  .buttons {
    display: flex;
    gap: 8px;
  }
  form .field {
    flex: 1;
    min-width: 0;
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
  .every {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
  }
  .every .segmented {
    flex: 1 1 260px;
    max-width: 360px;
  }
  .status:empty {
    display: none;
  }
  .problem {
    padding-left: 10px;
    border-left: 4px solid var(--am);
    overflow-wrap: anywhere;
  }
  ul {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li button {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 2px 10px;
    width: 100%;
    min-height: 44px;
    padding-block: 6px;
    text-align: left;
  }
  .name,
  .folder {
    overflow-wrap: anywhere;
  }
</style>
