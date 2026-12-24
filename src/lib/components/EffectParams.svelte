<script lang="ts">
  // Spec 037: los parametros del algoritmo cargado, dibujados a partir de su
  // descripcion. Se monta de nuevo al cambiar de procesador o de algoritmo.
  import { untrack } from "svelte";
  import { describeEffect, formatParam, type ParamSpec } from "../effect-params";
  import { EFFECTS } from "../effects";
  import { mixer } from "../stores/mixer.svelte";
  import { settings } from "../stores/settings.svelte";
  import type { ParamValue } from "../types";
  import Level from "./Level.svelte";

  let { fx, effect }: { fx: number; effect: number } = $props();

  const described = $derived(describeEffect(effect));
  const locked = $derived(settings.values.concert);
  let read = $state(false);

  // Sin descripcion, o si lo que manda la mesa no cuadra con ella, en crudo.
  const params = $derived(
    Array.from({ length: EFFECTS[effect].params }, (_, i) => i + 1).flatMap((param) => {
      const value = mixer.fxParams[fx]?.[param];
      if (!value) return [];
      const spec = described?.[param - 1];
      const fits = spec && (spec.kind === "list") === (value.type === "choice");
      return [{ param, value, spec: fits ? spec : undefined }];
    }),
  );

  untrack(() => void mixer.loadEffectParams(fx).then(() => (read = true)));

  function text(spec: ParamSpec | undefined, value: ParamValue): string {
    if (spec && spec.kind !== "list") return formatParam(spec, value.value);
    return value.value.toFixed(2);
  }

  function choose(param: number, value: number): void {
    mixer.setEffectParam(fx, param, { type: "choice", value });
  }

  function drag(param: number, on: boolean): void {
    if (on) mixer.beginDrag("fxparam", `${fx}:${param}`);
    else mixer.endDrag("fxparam", `${fx}:${param}`);
  }
</script>

<p class="muted-text">
  {described
    ? "Rangos pendientes de confirmar con la mesa."
    : "Este algoritmo aún no está descrito: se muestran sus parámetros en crudo, de 0 a 1."}
</p>

<div class="params">
  {#each params as { param, value, spec } (param)}
    {@const name = spec?.name ?? `Parámetro ${param}`}
    <div class="param">
      <span class="name">{name}</span>
      {#if value.type === "level"}
        <span class="mono">{text(spec, value)}</span>
        <div class="control">
          <Level
            value={value.value}
            label={name}
            valueText={text(spec, value)}
            zero={null}
            disabled={locked}
            onchange={(v) => mixer.setEffectParam(fx, param, { type: "level", value: v })}
            ondrag={(on) => drag(param, on)}
          />
        </div>
      {:else if spec?.kind === "list" && spec.options.length <= 3}
        <div class="control options" role="group" aria-label={name}>
          {#each spec.options as option, i (option)}
            <button aria-pressed={value.value === i} disabled={locked} onclick={() => choose(param, i)}>
              {option}
            </button>
          {/each}
        </div>
      {:else if spec?.kind === "list"}
        <select
          class="control"
          aria-label={name}
          value={value.value}
          disabled={locked}
          onchange={(e) => choose(param, Number(e.currentTarget.value))}
        >
          {#each spec.options as option, i (option)}
            <option value={i}>{option}</option>
          {/each}
        </select>
      {:else}
        <input
          class="control"
          type="number"
          min="0"
          max="255"
          step="1"
          aria-label={name}
          value={value.value}
          disabled={locked}
          onchange={(e) => {
            const next = e.currentTarget.valueAsNumber;
            if (Number.isInteger(next) && next >= 0 && next <= 255) choose(param, next);
            else e.currentTarget.value = String(value.value);
          }}
        />
      {/if}
    </div>
  {:else}
    <p class="muted-text">{read ? "Sin respuesta" : "Leyendo…"}</p>
  {/each}
</div>

<style>
  .params {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
    gap: 12px 26px;
  }
  .param {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-content: start;
    gap: 4px 8px;
  }
  .name {
    overflow-wrap: anywhere;
  }
  .control {
    grid-column: 1 / -1;
    min-width: 0;
  }
  .options {
    display: flex;
    gap: 4px;
  }
  .options button {
    flex: 1;
    min-width: 0;
    background: var(--p2);
  }
  .options button[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
  }
</style>
