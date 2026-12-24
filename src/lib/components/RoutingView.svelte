<script lang="ts">
  // De donde entra y a donde sale cada senal (specs 054 a 058).
  import { nav, type RouteTab } from "../stores/nav.svelte";
  import { settings } from "../stores/settings.svelte";
  import RoutingInputs from "./RoutingInputs.svelte";
  import RoutingOutputs from "./RoutingOutputs.svelte";
  import StereoLinks from "./StereoLinks.svelte";

  const TABS: { id: RouteTab; title: string; note: string }[] = [
    { id: "inputs", title: "Entradas", note: "Elige si cada canal escucha su conector o el ordenador." },
    { id: "outputs", title: "Salidas aux y LR", note: "Qué mezcla sale por cada conector." },
    { id: "p16", title: "Ultranet", note: "16 canales digitales para monitores personales." },
    { id: "usb", title: "USB", note: "Lo que recibe el ordenador al grabar." },
    { id: "links", title: "Enlaces estéreo", note: "Dos tiras vecinas que se mueven como una." },
  ];
  const tab = $derived(TABS.find((t) => t.id === nav.route) ?? TABS[0]);
</script>

<section class="routing">
  {#if settings.values.concert}
    <p class="concert" role="status">Modo concierto: el routing se ve pero no se cambia.</p>
  {/if}
  <div class="segmented tabs" role="group" aria-label="Routing">
    {#each TABS as { id, title } (id)}
      <button aria-pressed={tab.id === id} onclick={() => (nav.route = id)}>{title}</button>
    {/each}
  </div>
  <p class="muted-text">{tab.note}</p>
  {#if tab.id === "inputs"}
    <RoutingInputs />
  {:else if tab.id === "outputs"}
    <RoutingOutputs outputs={[{ kind: "aux", count: 6 }, { kind: "main", count: 1 }]} />
  {:else if tab.id === "p16"}
    <RoutingOutputs outputs={[{ kind: "p16", count: 16 }]} />
  {:else if tab.id === "usb"}
    <RoutingOutputs outputs={[{ kind: "usb", count: 18 }]} />
  {:else}
    <StereoLinks />
  {/if}
</section>

<style>
  .routing {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
    overflow-y: auto;
  }
  .routing > :global(*) {
    flex: none;
  }
  .concert {
    padding: 8px 12px;
    background: var(--p2);
    border-radius: 7px;
    font-size: 14px;
  }
  .tabs {
    align-self: flex-start;
    max-width: 100%;
    overflow-x: auto;
  }
</style>
