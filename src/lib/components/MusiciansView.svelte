<script lang="ts">
  // Specs 076 y 077: invitar a cada musico a su escucha y decidir que puede tocar.
  import { onMount } from "svelte";
  import { STRIP_COLORS } from "../colors";
  import { mixerClient } from "../mixer-client";
  import { PROBLEMS } from "../notices";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { server } from "../stores/server.svelte";
  import { settings } from "../stores/settings.svelte";
  import { BUS_NUMBERS, defaultName, displayName } from "../strips";
  import type { Device } from "../types";

  const POLL_MS = 2000;
  const KINDS = { phone: "Móvil", tablet: "Tablet", computer: "Ordenador" };
  const CEILINGS: [number | null, string][] = [
    [-6, "−6 dB"],
    [0, "0 dB"],
    [null, "Sin tope"],
  ];

  let copied = $state("");
  let forgetting = $state(false);

  onMount(() => {
    void server.refresh();
    const timer = setInterval(() => void server.refresh(), POLL_MS);
    return () => clearInterval(timer);
  });

  function busName(bus: number): string {
    return mixer.strip(`bus${bus}`)?.name || defaultName(`bus${bus}`);
  }

  /** "Móvil de Voz", y con numero si hay varios iguales. */
  function deviceName(device: Device, all: Device[]): string {
    const same = all.filter((d) => d.bus === device.bus && d.kind === device.kind);
    const number = same.length > 1 ? ` ${same.indexOf(device) + 1}` : "";
    return `${KINDS[device.kind]} de ${busName(device.bus)}${number}`;
  }

  const devices = $derived(
    (server.info?.devices ?? []).map((device, _, all) => ({
      ...device,
      name: deviceName(device, all),
    })),
  );

  const buses = $derived(
    BUS_NUMBERS.map((bus) => {
      const own = devices.filter((d) => d.bus === bus);
      return {
        bus,
        name: busName(bus),
        hue: (STRIP_COLORS[mixer.strip(`bus${bus}`)?.color ?? 0] ?? STRIP_COLORS[0]).hue,
        who: own.length ? own.map((d) => d.name).join(", ") : "Sin nadie",
      };
    }),
  );

  const bus = $derived(nav.monitorBus);
  // Si la elegida ya no existe se propone la primera, sin olvidarla (spec 181).
  const address = $derived(
    server.info?.addresses.includes(settings.values.serveAddress)
      ? settings.values.serveAddress
      : (server.info?.addresses[0] ?? ""),
  );
  const url = $derived.by(() => {
    const invite = server.info?.invites.find((i) => i.bus === bus);
    return invite && address ? `http://${address}:${server.info?.port}/#k=${invite.token}` : "";
  });
  const here = $derived(devices.filter((d) => d.bus === bus));
  const inputs = $derived(mixer.channels.filter((c) => /^ch\d+$/.test(c.id)));

  function time(at: number): string {
    return new Date(at).toLocaleTimeString("es-ES", { hour: "2-digit", minute: "2-digit" });
  }

  function visit(bus: number): void {
    nav.monitorBus = bus;
    nav.go("monitors");
  }

  function forgetAll(): void {
    forgetting = false;
    server.forgetAll();
  }

  async function copy(): Promise<void> {
    try {
      await navigator.clipboard.writeText(url);
      copied = url;
    } catch {
      // Sin permiso para el portapapeles: la direccion se puede seleccionar.
      copied = "";
    }
  }
</script>

<section class="musicians">
  {#each server.info?.notices ?? [] as notice (notice.id)}
    <div class="card notice" role="alert">
      <span>
        <strong>{busName(notice.bus)}: {PROBLEMS[notice.kind]}</strong>
        <small class="muted-text">A las {time(notice.at)}</small>
      </span>
      <span class="actions">
        <button onclick={() => visit(notice.bus)}>Ir a su escucha</button>
        <button class="primary" onclick={() => server.seen(notice.id)}>Visto</button>
      </span>
    </div>
  {/each}
  <div class="card serve">
    <span>
      <strong>Servir las escuchas</strong>
      <small class="muted-text">
        Cada músico entra desde el navegador de su móvil y solo puede tocar su escucha.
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
    {#if server.error}
      <p class="error" role="alert">{server.error}</p>
    {/if}
  </div>

  <div class="columns">
    <div class="card list" role="group" aria-label="Escucha">
      {#each buses as item (item.bus)}
        <button aria-pressed={bus === item.bus} onclick={() => (nav.monitorBus = item.bus)}>
          <span class="dot" style:background={item.hue} aria-hidden="true"></span>
          <span class="grow">
            {item.name}
            {#if server.info}<small>{item.who}</small>{/if}
          </span>
          <span class="mono number">B{item.bus}</span>
        </button>
      {/each}
    </div>

    <div class="detail">
      {#if server.info}
        <div class="card invite">
          {#if url}
            {#await mixerClient.serverQr(url) then svg}
              <img
                class="qr"
                alt={`Código QR de la escucha de ${busName(bus)}`}
                src={`data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`}
              />
            {:catch}
              <p class="error">No se ha podido dibujar el código.</p>
            {/await}
          {/if}
          <div class="how">
            <h2>Escucha de {busName(bus)}</h2>
            {#if url}
              <p>
                El músico apunta con la cámara y se le abre su escucha en el navegador. No instala
                nada y sirve también en iPhone.
              </p>
              <p class="mono muted-text url" data-testid="url">{url}</p>
              <div class="actions">
                <button onclick={copy}>{copied === url ? "Copiada" : "Copiar"}</button>
                <button onclick={() => nav.go("monitors")}>Ver su escucha</button>
                {#if server.info.addresses.length > 1}
                  <select
                    class="field mono"
                    aria-label="Dirección de este equipo"
                    value={address}
                    onchange={(e) => settings.set("serveAddress", e.currentTarget.value)}
                  >
                    {#each server.info.addresses as ip (ip)}
                      <option value={ip}>{ip}</option>
                    {/each}
                  </select>
                {/if}
              </div>
              <p class="muted-text">
                Si no carga, revisa que el móvil esté en la misma red que este equipo y que el
                cortafuegos deje pasar el puerto {server.info.port}.
              </p>
            {:else}
              <p class="error" role="alert">Este equipo no está en ninguna red.</p>
            {/if}
          </div>
        </div>
      {/if}

      <div class="card">
        <h2>Lo suyo</h2>
        <p class="muted-text">
          Sus canales: salen los primeros en su móvil o en un dispositivo bloqueado, y son lo que
          sube «Más de mí».
        </p>
        <div class="chips">
          {#each inputs as strip (strip.id)}
            <button
              aria-pressed={settings.values.ownChannels[bus - 1]?.includes(strip.id) ?? false}
              onclick={() => server.toggleOwn(bus, strip.id)}
            >
              {displayName(strip)}
            </button>
          {/each}
        </div>
      </div>

      {#if server.info}
        {#each here as device (device.id)}
          <div class="card device" data-testid={`device-${device.id}`}>
            <div class="head">
              <span>
                <strong>{device.name}</strong>
                <small class="muted-text">
                  <span
                    class="state"
                    class:on={device.connected && !device.paused}
                    aria-hidden="true"
                  ></span>
                  {device.paused ? "En pausa" : device.connected ? "Conectado" : "Sin conexión"}
                </small>
              </span>
              <span class="actions">
                <button onclick={() => server.setPaused(device, !device.paused)}>
                  {device.paused ? "Dejar entrar" : "Pausar"}
                </button>
                <button onclick={() => server.remove(device)}>Quitar acceso</button>
              </span>
            </div>
            <div class="rule">
              Puede tocar su volumen general
              <button
                class="switch"
                role="switch"
                aria-label="Puede tocar su volumen general"
                aria-checked={device.master}
                onclick={() => server.setRules(device, !device.master, device.ceiling)}
              >
                {device.master ? "Sí" : "No"}
              </button>
            </div>
            <div class="rule">
              Hasta dónde puede subir cada canal
              <div class="segmented" role="group" aria-label="Tope de subida">
                {#each CEILINGS as [db, label] (label)}
                  <button
                    aria-pressed={device.ceiling === db}
                    onclick={() => server.setRules(device, device.master, db)}
                  >
                    {label}
                  </button>
                {/each}
              </div>
            </div>
          </div>
        {:else}
          <div class="card"><p class="muted-text">Nadie está usando esta escucha.</p></div>
        {/each}

        <div class="card memory">
          <p class="muted-text">
            La app recuerda los móviles, sus permisos y los códigos QR para la próxima vez.
          </p>
          {#if forgetting}
            <div class="ask" role="alertdialog" aria-label="Confirmar">
              <span>Ningún móvil podrá entrar sin escanear un código nuevo.</span>
              <span class="actions">
                <button class="danger" onclick={forgetAll}>Sí, olvidarlos</button>
                <button onclick={() => (forgetting = false)}>Cancelar</button>
              </span>
            </div>
          {:else}
            <button onclick={() => (forgetting = true)}>Olvidar a todos</button>
          {/if}
        </div>

        <div class="card">
          <p class="muted-text">
            Los móviles hablan con esta app, no con la mesa, y la app solo deja pasar lo de su
            escucha. Si cierras la app el sonido sigue igual, pero no podrán ajustar hasta que la
            abras. Pon a los músicos en un wifi distinto al de la mesa: quien esté en su misma red
            puede controlarla entera con otra app.
          </p>
        </div>
      {/if}
    </div>
  </div>
</section>

<style>
  .notice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    box-shadow: inset 0 0 0 2px var(--am);
  }
  .musicians {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
    min-height: 0;
  }
  .serve {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 6px 16px;
  }
  .serve > span {
    flex: 1 1 200px;
  }
  small {
    display: block;
    font-size: 13px;
  }
  .switch {
    flex: none;
    min-width: 64px;
  }
  .switch[aria-checked="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  .columns {
    flex: 1;
    display: flex;
    gap: 10px;
    min-height: 0;
  }
  .list {
    flex: none;
    width: 250px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px;
    overflow-y: auto;
  }
  .list button {
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 58px;
    text-align: left;
  }
  .list button[aria-pressed="true"] {
    background: var(--p3);
    box-shadow: inset 0 0 0 2px var(--ac);
  }
  .dot {
    flex: none;
    width: 14px;
    height: 14px;
    border-radius: 4px;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  .grow,
  .grow small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .grow small,
  .number {
    color: var(--mu);
    font-size: 13px;
  }
  .detail {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
    max-width: 900px;
    overflow-y: auto;
  }
  .detail > * {
    flex: none;
  }
  .invite {
    display: flex;
    flex-wrap: wrap;
    gap: 22px;
    align-items: flex-start;
  }
  .qr {
    width: 200px;
    height: 200px;
    border-radius: 8px;
    background: #fff;
  }
  .how {
    flex: 1 1 240px;
    display: grid;
    gap: 10px;
    min-width: 0;
  }
  .url {
    overflow-wrap: anywhere;
    user-select: all;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  select {
    width: auto;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 10px;
  }
  .chips button[aria-pressed="true"] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  .device {
    display: grid;
    gap: 12px;
  }
  .head,
  .rule {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 16px;
  }
  .memory {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 16px;
  }
  .memory p {
    flex: 1 1 240px;
  }
  .ask {
    flex-basis: 100%;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 10px;
    border-radius: 8px;
    box-shadow: inset 0 0 0 2px var(--am);
  }
  .state {
    display: inline-block;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--mu);
  }
  .state.on {
    background: var(--ok);
  }
  .error {
    flex-basis: 100%;
    color: var(--am);
  }

  /* En estrecho los buses van arriba, en una fila que se desliza. */
  @media (max-width: 699.98px) {
    .columns {
      flex-direction: column;
      gap: 8px;
    }
    .list {
      width: auto;
      flex-direction: row;
      padding: 0;
      background: none;
      overflow-x: auto;
      overflow-y: hidden;
    }
    .list button {
      min-height: 44px;
    }
    .grow {
      flex: none;
      max-width: 130px;
    }
    .number {
      display: none;
    }
    .qr {
      margin: 0 auto;
    }
  }
</style>
