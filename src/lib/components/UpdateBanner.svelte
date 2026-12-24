<script lang="ts">
  // Spec 132: aviso de version nueva. En concierto no sale: instalar cierra la app.
  import { server } from "../stores/server.svelte";
  import { settings } from "../stores/settings.svelte";
  import { update } from "../stores/update.svelte";

  const version = $derived(
    update.dismissed || settings.values.concert ? null : (update.status?.available ?? null),
  );
</script>

{#if version}
  <div class="card banner" role="status">
    <span>
      {#if update.busy === "installing"}
        Descargando la versión {version}. La app se cerrará y volverá a abrirse.
      {:else}
        Hay una versión nueva: {version}. Al actualizar, la app se cierra y vuelve a abrirse.
        {#if server.info}Los móviles de los músicos se desconectarán.{/if}
      {/if}
      {#if update.error}<strong>No se ha podido actualizar: {update.error}</strong>{/if}
    </span>
    <span class="actions">
      <button disabled={update.busy !== null} onclick={() => update.install()}>Actualizar</button>
      <button disabled={update.busy !== null} onclick={() => (update.dismissed = true)}>
        Ahora no
      </button>
    </span>
  </div>
{/if}

<style>
  .banner {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: 8px 8px 0;
    box-shadow: inset 0 0 0 2px var(--ac);
  }
  .banner > span:first-child {
    flex: 1 1 240px;
  }
  strong {
    display: block;
  }
  .actions {
    display: flex;
    gap: 8px;
  }
</style>
