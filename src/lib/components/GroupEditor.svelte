<script lang="ts">
  // Spec 061: nombre, color, simbolo, canales y que comparte un grupo.
  import { STRIP_COLORS } from "../colors";
  import { groups, LINKED_TITLES } from "../stores/groups.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { displayName, stripLabel } from "../strips";
  import { SYMBOL_IDS, SYMBOLS } from "../symbols";
  import type { Group, LinkedParam } from "../types";
  import Icon from "./Icon.svelte";

  let { group, onclose }: { group: Group; onclose: () => void } = $props();

  const LINKED = Object.keys(LINKED_TITLES) as LinkedParam[];
  const strips = $derived(mixer.channels.filter((c) => c.id !== "lr"));
  let removing = $state(false);

  function toggle<T>(list: T[], item: T): T[] {
    return list.includes(item) ? list.filter((other) => other !== item) : [...list, item];
  }
</script>

<dialog
  class="card"
  aria-label={`Editar ${group.name}`}
  {onclose}
  {@attach (node) => node.showModal()}
>
  <header>
    <h2>{group.name}</h2>
    <button onclick={(e) => e.currentTarget.closest("dialog")?.close()}>Listo</button>
  </header>

  <label>
    Nombre
    <input
      class="field"
      maxlength="12"
      value={group.name}
      onchange={(e) => groups.update(group.id, { name: e.currentTarget.value.trim() || group.name })}
    />
  </label>

  <div class="colors" role="group" aria-label="Color">
    {#each STRIP_COLORS as color (color.index)}
      <button
        class={["color", { inverted: color.inverted }]}
        style:--hue={color.hue}
        aria-label={color.label}
        aria-pressed={group.color === color.index}
        onclick={() => groups.update(group.id, { color: color.index })}
      ></button>
    {/each}
  </div>

  <h3>Canales</h3>
  <p class="muted-text">Un canal puede estar en varios grupos.</p>
  <div class="grid" role="group" aria-label="Canales">
    {#each strips as strip (strip.id)}
      <button
        aria-pressed={group.members.includes(strip.id)}
        onclick={() => groups.update(group.id, { members: toggle(group.members, strip.id) })}
      >
        <small class="mono">{stripLabel(strip.id)}</small>
        {displayName(strip)}
      </button>
    {/each}
  </div>

  <h3>Qué comparten</h3>
  <p class="muted-text">
    Al mover uno de estos en un canal, se mueve en los demás. El fader del grupo mueve el volumen
    siempre.
  </p>
  <div class="grid" role="group" aria-label="Qué comparten">
    {#each LINKED as linked (linked)}
      <button
        aria-pressed={group.linked.includes(linked)}
        onclick={() => groups.update(group.id, { linked: toggle(group.linked, linked) })}
      >
        {LINKED_TITLES[linked]}
      </button>
    {/each}
  </div>

  <h3>Símbolo</h3>
  <div class="grid symbols" role="group" aria-label="Símbolo">
    <button aria-pressed={group.symbol === ""} onclick={() => groups.update(group.id, { symbol: "" })}>
      Ninguno
    </button>
    {#each SYMBOL_IDS as id (id)}
      <button
        aria-pressed={group.symbol === id}
        onclick={() => groups.update(group.id, { symbol: id })}
      >
        <Icon path={SYMBOLS[id].icon} />
        {SYMBOLS[id].title}
      </button>
    {/each}
  </div>

  <footer>
    {#if removing}
      <span>¿Borrar el grupo? Los canales no cambian.</span>
      <button
        class="danger"
        onclick={() => {
          groups.remove(group.id);
          onclose();
        }}
      >
        Borrar
      </button>
      <button onclick={() => (removing = false)}>Cancelar</button>
    {:else}
      <button onclick={() => (removing = true)}>Borrar grupo</button>
    {/if}
  </footer>
</dialog>

<style>
  dialog {
    width: min(640px, calc(100vw - 24px));
    max-height: min(720px, calc(100dvh - 24px));
    overflow-y: auto;
    color: inherit;
    border: 1px solid var(--ln);
  }
  dialog[open] {
    display: grid;
    gap: 10px;
    align-content: start;
  }
  dialog::backdrop {
    background: #000a;
  }
  header,
  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  header {
    justify-content: space-between;
  }
  header button,
  footer button {
    min-height: 44px;
  }
  label {
    display: grid;
    gap: 4px;
  }
  h3 {
    font-weight: 600;
    margin-top: 6px;
  }
  .colors {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .color,
  .color:hover:not(:disabled) {
    width: 44px;
    height: 44px;
    background: var(--hue);
  }
  .color.inverted,
  .color.inverted:hover:not(:disabled) {
    background: var(--ch-inv-bg);
    box-shadow: inset 0 -8px var(--hue);
  }
  .color[aria-pressed="true"] {
    outline: 3px solid var(--tx);
    outline-offset: 2px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
    gap: 6px;
  }
  .grid button {
    display: grid;
    justify-items: center;
    align-content: center;
    min-height: 44px;
    padding: 4px;
    line-height: 1.15;
  }
  .grid button[aria-pressed="true"],
  .grid button[aria-pressed="true"]:hover:not(:disabled) {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
</style>
