<script lang="ts">
  // Spec 001: lista de mezcladores con estados buscando / vacio / error.
  import { onMount } from "svelte";
  import { discovery } from "../stores/discovery.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import type { MixerInfo } from "../types";

  // RF-1: busqueda automatica al iniciar.
  onMount(() => {
    void discovery.search();
  });

  async function connect(info: MixerInfo): Promise<void> {
    await mixer.connect(info);
    nav.reset();
  }

  async function disconnect(): Promise<void> {
    await mixer.disconnect();
    nav.reset();
  }
</script>

<section class="discovery">
  {#if mixer.connected}
    <div class="session">
      <button onclick={() => nav.closeConnection()} disabled={mixer.connecting}>Volver</button>
      <button class="danger" onclick={disconnect} disabled={mixer.connecting}>
        Desconectar de {mixer.connected.name}
      </button>
    </div>
  {/if}

  <header>
    <h1>Mezcladores en la red</h1>
    <button
      onclick={() => discovery.search()}
      disabled={discovery.status === "searching" || mixer.connecting}
    >
      {discovery.status === "searching" ? "Buscando…" : "Buscar de nuevo"}
    </button>
  </header>

  {#if mixer.error && !mixer.connected}
    <p class="error">No se pudo conectar: {mixer.error}</p>
  {/if}

  {#if discovery.status === "searching" && discovery.mixers.length === 0}
    <p class="hint">Buscando mezcladores…</p>
  {:else if discovery.status === "error"}
    <p class="error">Error al buscar: {discovery.error}</p>
  {:else if discovery.status === "done" && discovery.mixers.length === 0}
    <p class="hint">No se encontró ningún mezclador.</p>
  {:else}
    <ul>
      {#each discovery.mixers as m (m.ip)}
        <li>
          <div>
            <strong>{m.name}</strong>
            <span class="muted-text mono">{m.model} · {m.ip} · fw {m.firmware}</span>
          </div>
          {#if mixer.connected?.ip === m.ip}
            <span class="muted-text">Conectada</span>
          {:else}
            <button class="primary" onclick={() => connect(m)} disabled={mixer.connecting}>
              {mixer.connecting ? "Conectando…" : "Conectar"}
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .discovery {
    max-width: 640px;
    margin: 0 auto;
    padding: 2rem 1.5rem;
    width: 100%;
    min-height: 0;
    overflow-y: auto;
  }
  .session {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    margin-bottom: 1.5rem;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    margin-bottom: 1.5rem;
  }
  ul {
    list-style: none;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 0.5rem;
  }
  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.75rem 1rem;
    background: var(--p);
    border-radius: 8px;
  }
  li div {
    display: grid;
    gap: 0.2rem;
  }
  .hint {
    color: var(--mu);
    font-size: 14px;
  }
  .error {
    color: var(--am);
  }
</style>
