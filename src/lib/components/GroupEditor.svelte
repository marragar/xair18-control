<script lang="ts">
  // Spec 061: nombre, color, simbolo, canales y que comparte un grupo.
  import { STRIP_COLORS } from "../colors";
  import { groups, LINKED_TITLES } from "../stores/groups.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { displayName, stripLabel } from "../strips";
  import { SYMBOL_IDS, SYMBOLS } from "../symbols";
  import type { Group, LinkedParam } from "../types";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";

  let { group, onclose }: { group: Group; onclose: () => void } = $props();

  const LINKED = Object.keys(LINKED_TITLES) as LinkedParam[];
  const strips = $derived(mixer.channels.filter((c) => c.id !== "lr"));
  let removing = $state(false);

  function toggle<T>(list: T[], item: T): T[] {
    return list.includes(item) ? list.filter((other) => other !== item) : [...list, item];
  }
</script>

<Modal title={`Editar ${group.name}`} {onclose}>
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
  <div class="choices" role="group" aria-label="Canales">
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
  <div class="choices" role="group" aria-label="Qué comparten">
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
  <div class="choices" role="group" aria-label="Símbolo">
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
</Modal>

<style>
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
</style>
