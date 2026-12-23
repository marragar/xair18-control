<script lang="ts">
  // Spec 048: el dispositivo solo ensena una escucha, sin navegacion. Salir pide
  // confirmacion.
  import { mixer } from "../stores/mixer.svelte";
  import MonitorMix from "./MonitorMix.svelte";
  import MoreOfMe from "./MoreOfMe.svelte";
  import NotifyTech from "./NotifyTech.svelte";
  import type { Problem } from "../types";

  let {
    bus,
    onexit,
    master = true,
    own = [],
    ceiling = null,
    notice,
    locked = false,
  }: {
    bus: number;
    onexit?: () => void;
    master?: boolean;
    own?: string[];
    ceiling?: number | null;
    /** Solo en el movil de un musico, que es quien tiene a quien avisar. */
    notice?: Problem | null;
    /** La escucha copia a otra: la lleva el tecnico (spec 060). */
    locked?: boolean;
  } = $props();

  let leaving = $state(false);
</script>

<header>
  <h1>Tu escucha</h1>
  <span class="where">
    <span class="dot" aria-hidden="true"></span>
    <span class="name">{onexit ? mixer.connected?.name : "Conectado"}</span>
  </span>
  {#if onexit}
    {#if leaving}
      <div class="confirm" role="alertdialog" aria-label="Salir del bloqueo">
        <span>¿Salir y ver toda la mesa?</span>
        <button class="danger" onclick={onexit}>Salir</button>
        <button onclick={() => (leaving = false)}>Seguir aquí</button>
      </div>
    {:else}
      <button class="exit" onclick={() => (leaving = true)}>Salir del bloqueo</button>
    {/if}
  {/if}
  {#if mixer.error}
    <p class="error" role="alert">{mixer.error}</p>
  {/if}
</header>

<main>
  <div class="side">
    {#if locked}
      <p class="card" role="status">Esta escucha la lleva el técnico. Pídele a él los cambios.</p>
    {:else}
      <MoreOfMe {bus} {own} />
    {/if}
    {#if notice !== undefined}
      <NotifyTech {notice} />
    {/if}
  </div>
  <div class="mix">
    <MonitorMix {bus} {master} {own} {ceiling} {locked} />
  </div>
</main>

<style>
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    min-height: 56px;
    padding: 6px 14px 6px 18px;
    background: var(--p);
  }
  .where {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .dot {
    flex: none;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--ok);
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--mu);
    font-size: 14px;
  }
  .exit {
    margin-left: auto;
  }
  .confirm {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin-left: auto;
  }
  .error {
    flex-basis: 100%;
    color: var(--am);
    font-size: 14px;
  }
  main {
    flex: 1;
    display: flex;
    gap: 10px;
    min-height: 0;
    padding: 10px;
  }
  .side {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 8px;
    width: 270px;
  }
  .mix {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .mix > :global(*) {
    flex: 1;
  }
  @media (max-width: 699.98px) {
    main {
      flex-direction: column;
      gap: 8px;
    }
    .side {
      width: auto;
    }
  }
</style>
