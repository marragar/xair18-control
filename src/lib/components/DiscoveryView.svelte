<script lang="ts">
  // Spec 001: lista de mezcladores con estados buscando / vacio / error.
  import { onMount } from "svelte";
  import { discovery } from "../stores/discovery.svelte";
  import { mixer } from "../stores/mixer.svelte";

  // RF-1: busqueda automatica al iniciar.
  onMount(() => {
    void discovery.search();
  });
</script>

<section class="discovery">
  <header>
    <h1>Mezcladores en la red</h1>
    <button
      onclick={() => discovery.search()}
      disabled={discovery.status === "searching" || mixer.connecting}
    >
      {discovery.status === "searching" ? "Buscando…" : "Buscar de nuevo"}
    </button>
  </header>

  {#if mixer.error}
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
            <span class="meta">{m.model} · {m.ip} · fw {m.firmware}</span>
          </div>
          <button onclick={() => mixer.connect(m)} disabled={mixer.connecting}>
            {mixer.connecting ? "Conectando…" : "Conectar"}
          </button>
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
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    margin-bottom: 1.5rem;
  }
  h1 {
    font-size: 1.25rem;
    margin: 0;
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
    background: var(--surface);
    border-radius: 8px;
  }
  li div {
    display: grid;
    gap: 0.2rem;
  }
  .meta,
  .hint {
    color: var(--muted);
    font-size: 0.875rem;
  }
  .error {
    color: var(--danger);
  }
</style>
