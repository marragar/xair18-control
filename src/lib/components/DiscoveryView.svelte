<script lang="ts">
  // Specs 001 y 068: lista de mesas con estados buscando / vacio / error.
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

<section class="connect">
  <div class="col">
    {#if mixer.connected}
      <div class="session">
        <button onclick={() => nav.closeConnection()} disabled={mixer.connecting}>Volver</button>
        <button class="danger" onclick={disconnect} disabled={mixer.connecting}>
          Desconectar de {mixer.connected.name}
        </button>
      </div>
    {/if}

    <header>
      <h1>Elige tu mesa</h1>
      <p>Este equipo tiene que estar en la misma red que la mesa.</p>
    </header>

    {#if mixer.error && !mixer.connected}
      <p class="error" role="alert">No se pudo conectar: {mixer.error}</p>
    {/if}

    {#if discovery.status === "searching" && discovery.mixers.length === 0}
      <p class="card" role="status">Buscando mesas en la red…</p>
    {:else if discovery.status === "error"}
      <p class="error" role="alert">Error al buscar: {discovery.error}</p>
    {:else if discovery.status === "done" && discovery.mixers.length === 0}
      <div class="card" role="status">
        <p>No se encontró ninguna mesa.</p>
        <p class="muted-text">
          Comprueba que está encendida y en la misma red que este equipo.
        </p>
      </div>
    {:else}
      <ul>
        {#each discovery.mixers as m (m.ip)}
          <li class="card">
            <div class="info">
              <strong>{m.name}</strong>
              <span class="muted-text">{m.model}, firmware {m.firmware}</span>
              <span class="muted-text mono">{m.ip}</span>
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

    <button
      class="search"
      onclick={() => discovery.search()}
      disabled={discovery.status === "searching" || mixer.connecting}
    >
      {discovery.status === "searching" ? "Buscando…" : "Buscar de nuevo"}
    </button>
  </div>
</section>

<style>
  .connect {
    width: 100%;
    min-height: 0;
    overflow-y: auto;
    padding: clamp(28px, 9vh, 110px) 18px 28px;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 18px;
    max-width: 560px;
    margin: 0 auto;
    overflow-wrap: anywhere;
  }
  .session {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 12px;
  }
  h1 {
    font-size: 32px;
  }
  header p {
    color: var(--mu);
  }
  ul {
    list-style: none;
    padding: 0;
    margin: 0;
    display: grid;
    gap: 10px;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 18px;
  }
  .info {
    display: grid;
    gap: 2px;
    min-width: 0;
  }
  strong {
    font-size: 20px;
  }
  li button {
    min-height: 48px;
    padding: 0 24px;
  }
  .search {
    align-self: flex-start;
  }
  .error {
    color: var(--am);
  }
</style>
