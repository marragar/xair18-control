<script lang="ts">
  // Spec 022: un parametro continuo, para arrastrar o escribir el valor.
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";
  import { formatValue, parseValue, type Unit } from "../units";
  import Level from "./Level.svelte";

  let {
    id,
    param,
    label,
    unit,
    home,
    disabled = false,
  }: {
    /** Tira. */
    id: string;
    param: string;
    label: string;
    unit: Unit;
    /** Posicion a la que va el doble toque; sin ella no hace nada. */
    home?: number;
    disabled?: boolean;
  } = $props();

  const setting = $derived(params.get(id, param));
  const text = $derived(setting ? formatValue(setting.value, unit) : "…");
</script>

<div class={["param", { off: disabled }]}>
  <span class="label">{label}</span>
  <input
    class="field mono"
    aria-label={`${label}, valor`}
    autocomplete="off"
    spellcheck="false"
    disabled={!setting || settings.values.concert}
    value={text}
    onfocus={(e) => e.currentTarget.select()}
    onchange={(e) => {
      params.set(id, param, parseValue(e.currentTarget.value, unit));
      // Lo escrito puede no valer: se ensena lo que ha quedado.
      e.currentTarget.value = text;
    }}
    onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
  />
  {#if setting}
    <div class="level">
      <Level
        value={setting.position}
        {label}
        valueText={text}
        zero={home ?? null}
        disabled={settings.values.concert}
        onchange={(position) => params.setPosition(id, param, position)}
        ondrag={(on) => params.drag(id, param, on)}
      />
    </div>
  {/if}
</div>

<style>
  .param {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 96px;
    align-items: center;
    gap: 2px 10px;
  }
  /* Se puede ajustar, pero ahora no actua. */
  .off {
    opacity: 0.6;
  }
  input {
    min-height: 32px;
    text-align: right;
    font-size: 14px;
  }
  .level {
    grid-column: 1 / -1;
    min-height: 36px;
  }
  @media (max-width: 699.98px), (pointer: coarse) {
    input {
      min-height: 44px;
    }
    .level {
      min-height: 44px;
    }
  }
</style>
