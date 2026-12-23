<script lang="ts">
  // Spec 072: ver y cambiar los atajos de teclado.
  import {
    actionLabel,
    DEFAULT_SHORTCUTS,
    SHORTCUT_GROUPS,
    shortcutOf,
    shortcutText,
    type ActionId,
  } from "../shortcuts";
  import { settings } from "../stores/settings.svelte";

  /** Accion que espera su nueva tecla. */
  let waiting = $state<ActionId | null>(null);
  let notice = $state("");

  function assign(id: ActionId, shortcut: string): void {
    const next = { ...settings.values.shortcuts };
    const before = (Object.keys(next) as ActionId[]).find(
      (other) => other !== id && shortcut !== "" && next[other] === shortcut,
    );
    if (before) next[before] = "";
    next[id] = shortcut;
    settings.set("shortcuts", next);
    notice = before
      ? `${shortcutText(shortcut)} era de «${actionLabel(before)}», que se queda sin tecla.`
      : "";
  }

  function press(e: KeyboardEvent, id: ActionId): void {
    if (waiting !== id || e.key === "Tab") return;
    // Ni pulsa el boton ni hace lo que hiciera esa tecla.
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      waiting = null;
      return;
    }
    const shortcut = shortcutOf(e);
    if (!shortcut) return;
    waiting = null;
    assign(id, shortcut);
  }
</script>

<div class="card">
  <div class="row">
    <span>
      Usar atajos de teclado
      <small class="muted-text">Actúan en Mezcla y en Canal, sobre la tira marcada</small>
    </span>
    <button
      class="switch"
      role="switch"
      aria-label="Usar atajos de teclado"
      aria-checked={settings.values.useShortcuts}
      onclick={() => settings.set("useShortcuts", !settings.values.useShortcuts)}
    >
      {settings.values.useShortcuts ? "Sí" : "No"}
    </button>
  </div>
  <p class="notice muted-text" role="status">
    {notice || "Pulsa en una tecla para cambiarla. Escape la deja como estaba."}
  </p>
</div>

{#each SHORTCUT_GROUPS as group (group.title)}
  <div class="card">
    <h2>{group.title}</h2>
    {#each group.actions as action (action.id)}
      {@const shortcut = settings.values.shortcuts[action.id]}
      <div class="row">
        <span>{action.label}</span>
        <button
          class={["key", "mono", { waiting: waiting === action.id }]}
          aria-label={`Tecla de ${action.label}: ${shortcut ? shortcutText(shortcut) : "ninguna"}`}
          onclick={() => (waiting = action.id)}
          onkeydown={(e) => press(e, action.id)}
          onblur={() => (waiting = null)}
        >
          {waiting === action.id ? "Pulsa una tecla" : shortcut ? shortcutText(shortcut) : "—"}
        </button>
        <button
          aria-label={`Quitar la tecla de ${action.label}`}
          disabled={!shortcut}
          onclick={() => assign(action.id, "")}
        >
          Quitar
        </button>
      </div>
    {/each}
  </div>
{/each}

<div>
  <button
    onclick={() => {
      settings.set("shortcuts", { ...DEFAULT_SHORTCUTS });
      notice = "Las teclas vuelven a ser las de fábrica.";
    }}
  >
    Volver a las teclas de fábrica
  </button>
</div>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-width: 800px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .row > span {
    flex: 1;
  }
  small {
    display: block;
  }
  .key {
    min-width: 150px;
    border: 1px solid var(--ln);
  }
  .key.waiting {
    border-color: var(--ac);
    color: var(--ac);
  }
  .switch {
    min-width: 64px;
  }
  .switch[aria-checked="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
</style>
