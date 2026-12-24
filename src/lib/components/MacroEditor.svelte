<script lang="ts">
  // Spec 063: nombre, pasos y disparador de una macro.
  import { macros, stepText } from "../stores/macros.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { BUS_NUMBERS, displayName, hasSends, stripLabel } from "../strips";
  import type { Macro, MacroStep, MacroTrigger } from "../types";
  import Modal from "./Modal.svelte";

  let { macro, onclose }: { macro: Macro; onclose: () => void } = $props();

  const ACTIONS = [
    ["mute", "Silenciar"],
    ["unmute", "Abrir"],
    ["fader", "Poner el fader a"],
    ["fader_by", "Subir o bajar el fader"],
    ["send", "Poner el envío a"],
    ["send_by", "Subir o bajar el envío"],
  ] as const;
  type Action = (typeof ACTIONS)[number][0];

  let action = $state<Action>("mute");
  let chosen = $state<string[]>([]);
  let db = $state(0);
  let bus = $state(1);
  let removing = $state(false);

  const sending = $derived(action === "send" || action === "send_by");
  // Al envio solo llegan las tiras que mandan a los buses.
  const strips = $derived(mixer.channels.filter((c) => !sending || hasSends(c.id)));
  const level = $derived(action !== "mute" && action !== "unmute");
  const usable = $derived(chosen.filter((id) => strips.some((s) => s.id === id)));

  function step(id: string): MacroStep {
    if (action === "mute" || action === "unmute") {
      return { kind: "mute", id, muted: action === "mute" };
    }
    if (action === "send" || action === "send_by") return { kind: action, id, bus, db };
    return { kind: action, id, db };
  }

  function add(): void {
    macros.update(macro.id, { steps: [...macro.steps, ...usable.map(step)] });
    chosen = [];
  }

  function trigger(patch: Partial<MacroTrigger>): void {
    const now = macro.trigger ?? { id: "ch1", when: "above" as const, db: 0 };
    macros.update(macro.id, { trigger: { ...now, ...patch } });
  }

  const number = (value: number) => (Number.isFinite(value) ? Math.max(-90, Math.min(60, value)) : 0);
</script>

<Modal title={`Editar ${macro.name}`} {onclose}>
  <label>
    Nombre
    <input
      class="field"
      maxlength="24"
      value={macro.name}
      onchange={(e) => macros.update(macro.id, { name: e.currentTarget.value.trim() || macro.name })}
    />
  </label>

  <h3>Pasos</h3>
  <ol>
    {#each macro.steps as item, at (at)}
      <li>
        <span>{stepText(item)}</span>
        <button
          aria-label={`Quitar: ${stepText(item)}`}
          onclick={() => macros.update(macro.id, { steps: macro.steps.filter((_, i) => i !== at) })}
        >
          Quitar
        </button>
      </li>
    {:else}
      <li class="muted-text">Todavía no hace nada.</li>
    {/each}
  </ol>

  <h3>Añadir</h3>
  <div class="line">
    <label>
      Qué hace
      <select class="field" bind:value={action}>
        {#each ACTIONS as [id, title] (id)}
          <option value={id}>{title}</option>
        {/each}
      </select>
    </label>
    {#if sending}
      <label>
        Bus
        <select class="field" bind:value={bus}>
          {#each BUS_NUMBERS as n (n)}
            <option value={n}>{n}</option>
          {/each}
        </select>
      </label>
    {/if}
    {#if level}
      <label>
        dB
        <input
          class="field mono"
          type="number"
          step="0.5"
          value={db}
          onchange={(e) => (db = number(e.currentTarget.valueAsNumber))}
        />
      </label>
    {/if}
  </div>
  <div class="choices" role="group" aria-label="En qué canales">
    {#each strips as strip (strip.id)}
      <button
        aria-pressed={chosen.includes(strip.id)}
        onclick={() =>
          (chosen = chosen.includes(strip.id)
            ? chosen.filter((id) => id !== strip.id)
            : [...chosen, strip.id])}
      >
        <small class="mono">{stripLabel(strip.id)}</small>
        {displayName(strip)}
      </button>
    {/each}
  </div>
  <button disabled={!usable.length} onclick={add}>Añadir a la macro</button>

  <h3>Dispararla sola</h3>
  <div class="line">
    <label>
      Cuándo
      <select
        class="field"
        value={macro.trigger?.when ?? ""}
        onchange={(e) => {
          const when = e.currentTarget.value as MacroTrigger["when"] | "";
          if (when === "") macros.update(macro.id, { trigger: null });
          else trigger({ when });
        }}
      >
        <option value="">Nunca, solo al pulsarla</option>
        <option value="above">El fader sube de</option>
        <option value="below">El fader baja de</option>
        <option value="muted">Se silencia</option>
        <option value="unmuted">Se abre</option>
      </select>
    </label>
    {#if macro.trigger}
      <label>
        Canal
        <select
          class="field"
          value={macro.trigger.id}
          onchange={(e) => trigger({ id: e.currentTarget.value })}
        >
          {#each mixer.channels as strip (strip.id)}
            <option value={strip.id}>{stripLabel(strip.id)} {displayName(strip)}</option>
          {/each}
        </select>
      </label>
      {#if macro.trigger.when === "above" || macro.trigger.when === "below"}
        <label>
          Umbral en dB
          <input
            class="field mono"
            type="number"
            step="0.5"
            value={macro.trigger.db}
            onchange={(e) => trigger({ db: number(e.currentTarget.valueAsNumber) })}
          />
        </label>
      {/if}
    {/if}
  </div>
  <p class="muted-text">Solo se dispara con la app abierta, y al cruzar el umbral.</p>

  <footer>
    {#if removing}
      <span>¿Borrar la macro?</span>
      <button
        class="danger"
        onclick={() => {
          macros.remove(macro.id);
          onclose();
        }}
      >
        Borrar
      </button>
      <button onclick={() => (removing = false)}>Cancelar</button>
    {:else}
      <button onclick={() => (removing = true)}>Borrar macro</button>
    {/if}
  </footer>
</Modal>

<style>
  ol {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .line input {
    width: 100px;
  }
</style>
