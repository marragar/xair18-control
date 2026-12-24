<script lang="ts">
  // Spec 023: lo que oye el gate o el compresor para decidir.
  import { KEY_FILTERS, keyOptions } from "../dynamics";
  import { mixer } from "../stores/mixer.svelte";
  import { params } from "../stores/params.svelte";
  import ParamSelect from "./ParamSelect.svelte";
  import ParamSlider from "./ParamSlider.svelte";
  import ParamSwitch from "./ParamSwitch.svelte";

  let { id, block, what }: { id: string; block: "gate" | "comp"; what: string } = $props();

  const options = $derived(keyOptions((strip) => mixer.strip(strip)));
  const on = $derived(!!params.get(id, `${block}.filter.on`)?.value);
</script>

<details>
  <summary>Lo que oye {what} para decidir</summary>
  <div class="key">
    <!-- El compresor del principal no puede escuchar otra tira (spec 026). -->
    {#if id !== "lr"}
      <ParamSelect {id} param="{block}.key" label="Escucha" {options} />
    {/if}
    <ParamSwitch {id} param="{block}.filter.on" label="Filtro" />
    <ParamSelect {id} param="{block}.filter.type" label="Tipo de filtro" options={KEY_FILTERS} />
    <ParamSlider
      {id}
      param="{block}.filter.freq"
      label="Frecuencia del filtro"
      unit="Hz"
      disabled={!on}
    />
  </div>
</details>

<style>
  details {
    border-top: 1px solid var(--ln);
  }
  summary {
    padding: 12px 0;
    cursor: pointer;
  }
  .key {
    display: grid;
    gap: 12px;
  }
</style>
