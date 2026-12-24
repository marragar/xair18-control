<script lang="ts">
  // Spec 063: las macros, para pulsarlas y para editarlas.
  import { macros, triggerText } from "../stores/macros.svelte";
  import MacroEditor from "./MacroEditor.svelte";

  let editing = $state<number | null>(null);
  const edited = $derived(macros.get(editing));
</script>

<div class="card macros">
  <h2>Macros</h2>
  {#each macros.all as macro (macro.id)}
    <div class="row">
      <button class="run" disabled={!macro.steps.length} onclick={() => macros.run(macro.id)}>
        <strong>{macro.name}</strong>
        <small>
          {macro.steps.length === 1 ? "1 paso" : `${macro.steps.length} pasos`}{macro.trigger
            ? `, sola ${triggerText(macro.trigger)}`
            : ""}
        </small>
      </button>
      <button aria-label={`Editar ${macro.name}`} onclick={() => (editing = macro.id)}>Editar</button>
    </div>
  {:else}
    <p class="muted-text">Una macro hace varios cambios de una vez, con un toque.</p>
  {/each}
  <button onclick={() => (editing = macros.add())}>Nueva macro</button>
  <p role="status">{macros.notice}</p>
</div>

{#if edited}
  <MacroEditor macro={edited} onclose={() => (editing = null)} />
{/if}

<style>
  .macros {
    display: grid;
    gap: 8px;
  }
  .row {
    display: flex;
    gap: 8px;
  }
  button {
    min-height: 44px;
  }
  .run {
    flex: 1;
    display: grid;
    justify-items: start;
    min-width: 0;
    padding: 8px 12px;
    text-align: left;
  }
  small {
    color: var(--mu);
  }
</style>
