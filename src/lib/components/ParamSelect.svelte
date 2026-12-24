<script lang="ts">
  // Spec 023: un parametro que se elige de una lista. Con `segmented`, botones.
  import { params } from "../stores/params.svelte";
  import { settings } from "../stores/settings.svelte";

  let {
    id,
    param,
    label,
    options,
    segmented = false,
  }: { id: string; param: string; label: string; options: string[]; segmented?: boolean } = $props();

  const setting = $derived(params.get(id, param));
</script>

{#if segmented}
  <div class="segmented" role="group" aria-label={label}>
    {#each options as option, index (option)}
      <button
        aria-pressed={setting?.value === index}
        disabled={!setting || settings.values.concert}
        onclick={() => params.set(id, param, index)}
      >
        {option}
      </button>
    {/each}
  </div>
{:else}
  <label>
    {label}
    <select
      class="field"
      disabled={!setting || settings.values.concert}
      value={String(setting?.value ?? "")}
      onchange={(e) => params.set(id, param, Number(e.currentTarget.value))}
    >
      {#each options as option, index (option)}
        <option value={String(index)}>{option}</option>
      {/each}
    </select>
  </label>
{/if}

<style>
  .segmented {
    max-width: 100%;
    overflow-x: auto;
  }
  .segmented button {
    padding: 0 9px;
  }
  label {
    display: grid;
    gap: 4px;
    min-width: 0;
  }
</style>
