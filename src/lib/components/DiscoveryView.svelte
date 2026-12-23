<script lang="ts">
  // Specs 001, 052 y 068: lista de mesas con estados buscando / vacio / error,
  // y conexion escribiendo la IP.
  import { onMount } from "svelte";
  import { errorMessage } from "../mixer-client";
  import { discovery } from "../stores/discovery.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { connectTo, lastMixer } from "../stores/session.svelte";

  /** Spec 052, RF-6: IPv4 sin ceros a la izquierda, como la acepta el backend. */
  const OCTET = "(25[0-5]|2[0-4]\\d|1\\d\\d|[1-9]?\\d)";
  const IPV4 = new RegExp(`^${OCTET}(\\.${OCTET}){3}$`);

  let ip = $state("192.168.1.1");
  let ipError = $state<string | null>(null);
  const busy = $derived(mixer.connecting || discovery.probing);

  // RF-1: busqueda automatica al iniciar.
  onMount(() => {
    void discovery.search();
  });

  // Spec 052, RF-4 a RF-6.
  async function connectByIp(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    ipError = null;
    // El teclado numerico en espanol ofrece la coma, no el punto.
    const address = ip.trim().replaceAll(",", ".");
    if (!IPV4.test(address)) {
      ipError = "Esa IP no es válida. Ejemplo: 192.168.1.1";
      return;
    }
    ip = address;
    try {
      const found = await discovery.find(address);
      if (found) await connectTo(found);
      else ipError = `No hay ninguna mesa en ${address}.`;
    } catch (e) {
      ipError = `No se pudo preguntar a ${address}: ${errorMessage(e)}`;
    }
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
        <button onclick={() => nav.closeConnection()} disabled={busy}>Volver</button>
        <button class="danger" onclick={disconnect} disabled={busy}>
          Desconectar de {mixer.connected.name}
        </button>
      </div>
    {/if}

    <header>
      <h1>Elige tu mesa</h1>
      <p>Este equipo tiene que estar en la misma red que la mesa.</p>
    </header>

    {#if lastMixer.trying}
      <p class="card" role="status">Entrando en la mesa de la última vez…</p>
    {/if}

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
              <button class="primary" onclick={() => connectTo(m)} disabled={busy}>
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
      disabled={discovery.status === "searching" || busy}
    >
      {discovery.status === "searching" ? "Buscando…" : "Buscar de nuevo"}
    </button>

    <form class="card manual" onsubmit={connectByIp}>
      <h2><label for="mixer-ip">¿No aparece? Escribe su IP</label></h2>
      <div class="row">
        <input
          id="mixer-ip"
          class="field mono"
          inputmode="decimal"
          autocomplete="off"
          spellcheck="false"
          aria-describedby="mixer-ip-help"
          bind:value={ip}
          oninput={() => (ipError = null)}
        />
        <button type="submit" disabled={busy}>
          {busy ? "Conectando…" : "Conectar"}
        </button>
      </div>
      {#if ipError}
        <p class="error" role="alert">{ipError}</p>
      {/if}
      <p id="mixer-ip-help" class="muted-text">
        Si te has conectado al wifi de la propia mesa, es 192.168.1.1.
      </p>
    </form>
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
  .manual {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .row {
    display: flex;
    gap: 8px;
  }
  input {
    flex: 1;
    min-width: 0;
  }
  .error {
    color: var(--am);
  }
</style>
