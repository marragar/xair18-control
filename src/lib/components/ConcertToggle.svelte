<script lang="ts">
  // Spec 073: entrar en modo concierto de un toque; salir pide confirmacion.
  import { settings } from "../stores/settings.svelte";

  let leaving = $state(false);

  function set(on: boolean): void {
    leaving = false;
    settings.set("concert", on);
  }
</script>

{#if !settings.values.concert}
  <button onclick={() => set(true)}>Modo concierto</button>
{:else if leaving}
  <div class="confirm" role="alertdialog" aria-label="Salir del modo concierto">
    <span>¿Desbloquear todo?</span>
    <button class="danger" onclick={() => set(false)}>Desbloquear</button>
    <button onclick={() => (leaving = false)}>Seguir</button>
  </div>
{:else}
  <button class="primary" aria-pressed="true" onclick={() => (leaving = true)}>En concierto</button>
{/if}

<style>
  button {
    white-space: nowrap;
  }
  .confirm {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
</style>
