<script lang="ts">
  import { MediaQuery } from "svelte/reactivity";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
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
</header>

<style>
  .notice,
  .notice:hover:not(:disabled) {
    background: var(--am);
    color: var(--am-ink);
    font-weight: 600;
  }
  header {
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
    margin-left: auto;
    background: var(--am);
    color: var(--am-ink);
    font-weight: 600;
  }
  .error {
    min-width: 0;
    margin-left: auto;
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
