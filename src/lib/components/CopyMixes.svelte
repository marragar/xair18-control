<script lang="ts">
  // Spec 060: copiar, reiniciar y enlazar escuchas. Lo que borra niveles pide
  // confirmacion, porque no se puede deshacer.
  import { busName, links, sourceName } from "../stores/links.svelte";
  import { settings } from "../stores/settings.svelte";
  import { BUS_NUMBERS } from "../strips";
  import type { Link } from "../types";

  const SOURCES = [null, ...BUS_NUMBERS];
  const MODES: { mode: Link["mode"]; label: string; note: string }[] = [
    {
      mode: "exact",
      label: "Copia exacta",
      note: "El destino repite cada cambio tuyo y no se puede tocar. Lo que mueva un músico desde su móvil no se copia.",
    },
    {
      mode: "relative",
      label: "Mantener diferencias",
      note: "Si tú subes 3 dB en el origen, sube 3 dB en el destino. Lo que mueva un músico desde su móvil se queda solo en su bus.",
    },
  ];

  let from = $state<number | null>(null);
  let chosen = $state<number[]>([]);
  let mode = $state<Link["mode"]>("exact");
  let asking = $state<{ question: string; action: () => Promise<void> } | null>(null);
  let warning = $state("");

  const to = $derived(chosen.filter((bus) => bus !== from).sort());
  const names = $derived(to.map(busName).join(", "));
  const off = $derived(links.busy || settings.values.concert);

  function toggle(bus: number): void {
    chosen = chosen.includes(bus) ? chosen.filter((b) => b !== bus) : [...chosen, bus];
    asking = null;
    warning = "";
  }

  function choose(source: number | null): void {
    from = source;
    asking = null;
    warning = "";
  }

  /** Comprueba el destino y, si borra algo, pregunta antes. */
  function start(problem: string | null, question: string, action: () => Promise<void>): void {
    asking = null;
    warning = to.length ? (problem ?? "") : "Elige al menos un bus de destino.";
    if (warning) return;
    if (question) asking = { question, action };
    else void action();
  }

  const copy = () =>
    start(
      links.blocked(from, to),
      `¿Copiar ${sourceName(from)} en ${names}? Se pierde lo que hubiera y no se puede deshacer. El destino queda en mute.`,
      () => links.copy(from, to),
    );

  const reset = () =>
    start(
      links.blocked(undefined, to),
      `¿Apagar todos los envíos de ${names}? No se puede deshacer.`,
      () => links.reset(to),
    );

  const link = () =>
    start(
      links.unlinkable(from, to),
      mode === "exact"
        ? `¿Enlazar? ${names} pasa a ser una copia de ${sourceName(from)} y se pierde lo que tuviera.`
        : "",
      () => links.link(from, to, mode),
    );

  function confirm(): void {
    const action = asking?.action;
    asking = null;
    void action?.();
  }
</script>

<div class="card">
  <h2>Copiar y enlazar escuchas</h2>

  <h3>Desde</h3>
  <div class="chips" role="group" aria-label="Desde">
    {#each SOURCES as source (source)}
      <button aria-pressed={from === source} onclick={() => choose(source)}>
        {sourceName(source)}
      </button>
    {/each}
  </div>

  <h3>Hacia</h3>
  <div class="chips" role="group" aria-label="Hacia">
    {#each BUS_NUMBERS as bus (bus)}
      <button aria-pressed={to.includes(bus)} disabled={bus === from} onclick={() => toggle(bus)}>
        {busName(bus)}
      </button>
    {/each}
  </div>

  <div class="actions">
    <button class="primary" disabled={off} onclick={copy}>Copiar una vez</button>
    <button disabled={off} onclick={reset}>Poner destino a cero</button>
  </div>
  <div class="actions">
    <button class="primary" disabled={off} onclick={link}>Enlazar</button>
    <div class="segmented" role="group" aria-label="Tipo de enlace">
      {#each MODES as option (option.mode)}
        <button aria-pressed={mode === option.mode} onclick={() => (mode = option.mode)}>
          {option.label}
        </button>
      {/each}
    </div>
  </div>
  <p class="muted-text">{MODES.find((option) => option.mode === mode)?.note}</p>

  {#if asking}
    <div class="ask" role="alertdialog" aria-label="Confirmar">
      <span>{asking.question}</span>
      <span class="actions">
        <button class="danger" onclick={confirm}>Sí, hacerlo</button>
        <button onclick={() => (asking = null)}>Cancelar</button>
      </span>
    </div>
  {/if}
  {#if settings.values.concert}
    <p class="muted-text">En modo concierto no se puede copiar ni enlazar.</p>
  {/if}
  {#if warning || links.error}
    <p class="warning" role="alert">{warning || links.error}</p>
  {:else if links.busy}
    <p class="muted-text" role="status">Escribiendo en la mesa…</p>
  {:else if links.done}
    <p role="status">{links.done}</p>
  {/if}
</div>

<div class="card">
  <h2>Enlaces activos</h2>
  {#each links.all as item (item.bus)}
    <div class="link">
      <span>
        <strong>{sourceName(item.from)} → {busName(item.bus)}</strong>
        <small class="muted-text">
          {item.mode === "exact" ? "Copia exacta" : "Mantiene diferencias"}
        </small>
      </span>
      <button disabled={links.busy} onclick={() => links.unlink(item.bus)}>Soltar</button>
    </div>
  {:else}
    <p class="muted-text">Ningún bus está enlazado.</p>
  {/each}
  <p class="muted-text">
    Los enlaces los mantiene esta app: funcionan mientras está abierta y conectada.
  </p>
</div>

<style>
  .card {
    display: grid;
    gap: 10px;
  }
  h3 {
    font-size: 14px;
    color: var(--mu);
  }
  .chips,
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .chips button {
    min-height: 44px;
  }
  .chips button[aria-pressed="true"] {
    background: var(--p3);
    box-shadow: inset 0 0 0 2px var(--ac);
  }
  .ask {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 10px;
    border-radius: 8px;
    box-shadow: inset 0 0 0 2px var(--am);
  }
  .warning {
    color: var(--am);
  }
  .link {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
  }
  small {
    display: block;
  }
</style>
