<script lang="ts">
  import { MediaQuery } from "svelte/reactivity";
  import { feedback, sourceName } from "../stores/feedback.svelte";
  import { history } from "../stores/history.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { scenes } from "../stores/scenes.svelte";
  import { PROBLEMS } from "../notices";
  import { server } from "../stores/server.svelte";
  import { settings } from "../stores/settings.svelte";
  import ConcertToggle from "./ConcertToggle.svelte";

  let { title }: { title: string } = $props();

  const narrow = new MediaQuery("max-width: 699.98px");
  // En el movil no cabe en todas las pantallas: esta en la mezcla, y en las
  // demas solo si ya se esta en concierto, para poder salir.
  const concert = $derived(!narrow.current || nav.section === "mix" || settings.values.concert);

  const notices = $derived(server.info?.notices ?? []);
  // Con uno solo se lee que pasa sin abrir nada.
  const notice = $derived.by(() => {
    if (notices.length !== 1) return `${notices.length} avisos`;
    const [{ bus, kind }] = notices;
    const who = mixer.strip(`bus${bus}`)?.name || `Bus ${bus}`;
    return `${who}: ${PROBLEMS[kind].toLowerCase()}`;
  });
</script>

<header>
  <h1>{title}</h1>
  <button class="mixer" title="Abrir la conexión" onclick={() => nav.openConnection()}>
    <span class="dot" aria-hidden="true"></span>
    <span class="name">{mixer.connected?.name}, conectada</span>
  </button>
  {#if scenes.current}
    <button class="scene" title="Abrir las escenas" onclick={() => nav.go("scenes")}>
      <span class="muted-text">Escena</span>
      {String(scenes.current.number).padStart(2, "0")}
      {scenes.current.name}
    </button>
  {/if}
  <button
    class="undo"
    disabled={!history.next}
    aria-label={history.next ? `Deshacer: ${history.next}` : "Deshacer"}
    title={history.next ? `Deshacer: ${history.next}` : "No hay nada que deshacer"}
    onclick={() => history.undo()}
  >
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5 4 10l5 5M4 10h10a5 5 0 0 1 0 10h-3" /></svg>
    <span class="word">Deshacer</span>
  </button>
  {#if feedback.on && feedback.channel}
    <button
      class={{ notice: feedback.howls.length > 0 }}
      onclick={() => {
        nav.tool = "feedback";
        nav.go("tools");
      }}
    >
      {feedback.howls.length ? "Posible acople" : "Acoples"}: {sourceName(feedback.channel)}
    </button>
  {/if}
  {#if notices.length}
    <button class="notice" onclick={() => nav.go("musicians")}>{notice}</button>
  {/if}
  {#if mixer.solos > 0}
    <button class="solos" onclick={() => mixer.clearSolos()}>Quitar solos ({mixer.solos})</button>
  {/if}
  {#if concert}
    <ConcertToggle />
  {/if}
  {#if mixer.error}
    <p class="error" role="alert">{mixer.error}</p>
  {/if}
  <p class={["toast", { empty: !history.notice }]} role="status">{history.notice}</p>
</header>

<style>
  .notice,
  .notice:hover:not(:disabled) {
    background: var(--am);
    color: var(--am-ink);
    font-weight: 600;
  }
  header {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    min-height: 56px;
    padding: 6px 14px 6px 18px;
    background: var(--p);
  }
  .mixer {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    min-height: 44px;
    padding: 0 6px;
    background: transparent;
  }
  .scene {
    overflow: hidden;
    max-width: 300px;
    min-height: 44px;
    background: transparent;
    text-overflow: ellipsis;
    white-space: nowrap;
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
  }
  .solos,
  .solos:hover:not(:disabled) {
    flex: none;
    background: var(--am);
    color: var(--am-ink);
    font-weight: 600;
  }
  .undo {
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    margin-left: auto;
  }
  .undo svg {
    width: 20px;
    height: 20px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
  }
  /* Flota bajo la barra para no descolocar nada. */
  .toast {
    position: absolute;
    z-index: 5;
    top: calc(100% + 6px);
    right: 14px;
    max-width: calc(100vw - 28px);
    padding: 9px 14px;
    border: 1px solid var(--ln);
    border-radius: 8px;
    background: var(--p2);
    box-shadow: 0 4px 14px #0008;
    pointer-events: none;
  }
  .toast.empty {
    display: none;
  }
  @media (max-width: 699.98px) {
    header {
      gap: 8px;
    }
    .word,
    .scene {
      display: none;
    }
  }
  .error {
    min-width: 0;
    color: var(--am);
    font-size: 14px;
  }
  /* En el movil el aviso ocupa su propia linea. */
  @media (max-width: 699.98px) {
    .notice {
      order: 1;
      flex-basis: 100%;
    }
  }
</style>
