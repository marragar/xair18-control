<script lang="ts">
  // Spec 076: servir las escuchas y ver la direccion de cada una.
  import { onMount } from "svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { server } from "../stores/server.svelte";
  import { defaultName } from "../strips";

  let chosen = $state("");
  let copied = $state<number | null>(null);

  onMount(() => void server.refresh());

  const address = $derived(
    server.info?.addresses.includes(chosen) ? chosen : (server.info?.addresses[0] ?? ""),
  );

  const links = $derived(
    (server.info?.invites ?? []).map(({ bus, token }) => ({
      bus,
      name: mixer.strip(`bus${bus}`)?.name || defaultName(`bus${bus}`),
      url: `http://${address}:${server.info?.port}/#k=${token}`,
    })),
  );

  async function copy(bus: number, url: string): Promise<void> {
    try {
      await navigator.clipboard.writeText(url);
      copied = bus;
    } catch {
      // Sin permiso para el portapapeles: la direccion se puede seleccionar.
      copied = null;
    }
  }
</script>

<section class="musicians">
  <div class="card">
    <div class="row">
      <span>
        <strong>Servir las escuchas</strong>
        <small class="muted-text">
          Cada músico entra desde el navegador de su móvil, sin instalar nada, y solo puede tocar su
          escucha.
        </small>
      </span>
      <button
        class="switch"
        role="switch"
        aria-label="Servir las escuchas"
        aria-checked={server.info !== null}
        disabled={server.busy}
        onclick={() => server.toggle()}
      >
        {server.info ? "Sí" : "No"}
      </button>
    </div>
    {#if server.error}
      <p class="error" role="alert">{server.error}</p>
    {/if}
  </div>

  {#if server.info}
    <div class="card">
      {#if !address}
        <p class="error" role="alert">Este equipo no está en ninguna red.</p>
      {:else}
        <p class="muted-text">
          El móvil tiene que estar en la misma red que este equipo. Si no carga, revisa que el
          cortafuegos deje pasar el puerto {server.info.port}.
        </p>
        {#if server.info.addresses.length > 1}
          <label class="row">
            Dirección de este equipo
            <select class="field mono" value={address} onchange={(e) => (chosen = e.currentTarget.value)}>
              {#each server.info.addresses as ip (ip)}
                <option value={ip}>{ip}</option>
              {/each}
            </select>
          </label>
        {/if}
        <ul>
          {#each links as link (link.bus)}
            <li>
              <span class="name"><span class="mono">B{link.bus}</span> {link.name}</span>
              <span class="mono url" data-testid={`url-${link.bus}`}>{link.url}</span>
              <button onclick={() => copy(link.bus, link.url)}>
                {copied === link.bus ? "Copiada" : "Copiar"}
              </button>
            </li>
          {/each}
        </ul>
        <p class="muted-text">
          Las direcciones dejan de valer al cerrar la app. No las compartas fuera del grupo.
        </p>
      {/if}
    </div>
  {/if}
</section>

<style>
  .musicians {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    overflow-y: auto;
  }
  .card {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-width: 800px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 6px 16px;
  }
  .row > span {
    flex: 1 1 200px;
  }
  small {
    display: block;
  }
  .switch {
    min-width: 64px;
  }
  .switch[aria-checked="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  select {
    width: auto;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 8px;
  }
  li {
    display: grid;
    grid-template-columns: 130px minmax(0, 1fr) auto;
    align-items: center;
    gap: 4px 10px;
    padding: 8px 10px;
    background: var(--p2);
    border-radius: 8px;
  }
  li button {
    background: var(--p3);
  }
  .url {
    font-size: 13px;
    overflow-wrap: anywhere;
    user-select: all;
  }
  .error {
    color: var(--am);
  }
  @media (max-width: 699.98px) {
    li {
      grid-template-columns: minmax(0, 1fr) auto;
    }
    .url {
      grid-column: 1 / -1;
      grid-row: 2;
    }
  }
</style>
