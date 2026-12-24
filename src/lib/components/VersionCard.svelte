<script lang="ts">
  // Spec 132: que version es esta y si hay otra, dentro de Ajustes.
  import { onMount } from "svelte";
  import { settings } from "../stores/settings.svelte";
  import { update } from "../stores/update.svelte";

  const status = $derived(update.status);
  /** Ya se ha preguntado desde aqui, y no solo al abrir. */
  let asked = $state(false);

  onMount(() => {
    if (!update.status) void update.check(true);
  });

  async function search(): Promise<void> {
    asked = true;
    update.dismissed = false;
    await update.check();
  }
</script>

{#if status}
  <div class="card">
    <h2>Versión</h2>
    <p>Tienes la {status.current}.</p>
    {#if !status.enabled}
      <p class="muted-text">Esta copia no busca actualizaciones.</p>
    {:else}
      {#if status.available}
        <p>Ya está la {status.available}.</p>
        {#if settings.values.concert}
          <p class="muted-text">Sal del modo concierto para instalarla.</p>
        {/if}
      {:else if asked && !update.busy && !update.error}
        <p class="muted-text">Es la última publicada.</p>
      {/if}
      {#if update.error}<p>No se ha podido: {update.error}</p>{/if}
      <div>
        <button disabled={update.busy !== null} onclick={search}>
          {update.busy === "checking" ? "Buscando…" : "Buscar actualizaciones"}
        </button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-width: 800px;
  }
</style>
