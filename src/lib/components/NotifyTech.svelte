<script lang="ts">
  // Spec 101: el musico avisa al tecnico con un toque. Que el aviso siga puesto
  // lo dice el ordenador (`notice`), no este movil.
  import { errorMessage, mixerClient } from "../mixer-client";
  import { PROBLEMS, PROBLEM_IDS } from "../notices";
  import type { Problem } from "../types";

  let { notice }: { notice: Problem | null } = $props();

  let choosing = $state(false);
  let error = $state("");

  async function send(kind: Problem | null): Promise<void> {
    choosing = false;
    error = "";
    try {
      await mixerClient.notifyTechnician(kind);
    } catch (e) {
      error = errorMessage(e);
    }
  }
</script>

{#if notice}
  <div class="card sent" role="status">
    <span>
      <strong>{PROBLEMS[notice]}</strong>
      <small class="muted-text">Avisado. El técnico aún no lo ha visto.</small>
    </span>
    <button onclick={() => send(null)}>Ya está</button>
  </div>
{:else if choosing}
  <div class="card">
    <div class="head">
      <strong>¿Qué pasa?</strong>
      <button onclick={() => (choosing = false)}>Cerrar</button>
    </div>
    <div class="options">
      {#each PROBLEM_IDS as id (id)}
        <button onclick={() => send(id)}>{PROBLEMS[id]}</button>
      {/each}
    </div>
  </div>
{:else}
  <button class="open" onclick={() => (choosing = true)}>Avisar al técnico</button>
{/if}
{#if error}
  <p class="error" role="alert">{error}</p>
{/if}

<style>
  .card {
    display: grid;
    gap: 8px;
    padding: 10px;
  }
  .sent {
    grid-template-columns: 1fr auto;
    align-items: center;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .options {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .options button,
  .open {
    min-height: 52px;
  }
  small {
    display: block;
  }
  .error {
    color: var(--am);
    font-size: 14px;
  }
</style>
