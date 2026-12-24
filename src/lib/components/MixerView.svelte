<script lang="ts">
  // Spec 002: las tiras de la mesa. Spec 013: franja de panorama. Spec 017: en
  // estrecho el master va a la derecha de las tiras; en ancho, en AppShell.
  import { onMount } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import { groups } from "../stores/groups.svelte";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { settings } from "../stores/settings.svelte";
  import { BUS_NUMBERS, FX_NUMBERS, LAYERS, layerStrips, targetLabel } from "../strips";
  import type { SendTarget } from "../strips";
  import ChannelStrip from "./ChannelStrip.svelte";
  import GroupEditor from "./GroupEditor.svelte";
  import GroupStrip from "./GroupStrip.svelte";
  import Panorama from "./Panorama.svelte";

  // La pantalla se monta de nuevo al cambiar de escena (spec 043).
  onMount(() => {
    faders(nav.sendTo);
  });

  const narrow = new MediaQuery("max-width: 699.98px");
  let panorama = $state(false);

  const strips = $derived(layerStrips(nav.layer, mixer.channels, groups.chosen(nav.layer)));
  const master = $derived(mixer.strip("lr"));
  // Spec 061: la lista de grupos, o los canales del que se abre.
  const open = $derived(nav.layer === "groups" ? groups.get(nav.group) : undefined);
  const listing = $derived(nav.layer === "groups" && !open);
  let editing = $state<number | null>(null);
  const edited = $derived(groups.get(editing));
  const gang = $derived(groups.picked.length);

  const TARGETS: SendTarget[] = [
    ...BUS_NUMBERS.map((n): SendTarget => ({ kind: "bus", n })),
    ...FX_NUMBERS.map((n): SendTarget => ({ kind: "fx", n })),
  ];

  /** Que mueven los faders: la mezcla principal o los envios a un bus o efecto. */
  function faders(to: SendTarget | null): void {
    nav.sendTo = to;
    if (to?.kind === "bus") void mixer.loadBusSends(to.n);
    if (to?.kind === "fx") void mixer.loadFxSends(to.n);
  }

  function isCurrent(to: SendTarget): boolean {
    return nav.sendTo?.kind === to.kind && nav.sendTo.n === to.n;
  }

  /** La rueda del raton, vertical, desplaza las tiras. */
  function wheel(event: WheelEvent & { currentTarget: HTMLElement }): void {
    if (Math.abs(event.deltaY) > Math.abs(event.deltaX)) {
      event.currentTarget.scrollLeft += event.deltaY;
    }
  }
</script>

<div class="tools">
  <div class="segmented" role="group" aria-label="Capa de tiras">
    {#each LAYERS as layer (layer.id)}
      <button aria-pressed={nav.layer === layer.id} onclick={() => (nav.layer = layer.id)}>
        {layer.title}
      </button>
    {/each}
  </div>
  <div class="destination">
    <span class="muted-text">Faders</span>
    <div class="segmented" role="group" aria-label="Qué mueven los faders">
      <button aria-pressed={nav.sendTo === null} onclick={() => faders(null)}>LR</button>
      {#each TARGETS as to (targetLabel(to))}
        <button aria-pressed={isCurrent(to)} onclick={() => faders(to)}>{targetLabel(to)}</button>
      {/each}
    </div>
  </div>
  {#if !listing}
    <button
      aria-pressed={groups.picking}
      onclick={() => (groups.picking || gang ? void groups.release() : (groups.picking = true))}
    >
      Elegir varios
    </button>
  {/if}
  {#if !narrow.current}
    <button aria-pressed={panorama} onclick={() => (panorama = !panorama)}>
      {panorama ? "Ocultar panorama" : "Ver panorama"}
    </button>
  {/if}
</div>
{#if !narrow.current && panorama}
  <Panorama channels={strips} />
{/if}

{#if nav.sendTo !== null}
  {@const to = nav.sendTo}
  {@const name = mixer.strip(`${to.kind}${to.n}`)?.name}
  <p class="sending" role="status">
    <span>
      Faders: envíos al {to.kind === "bus" ? "bus" : "efecto"}
      {to.n}{name ? ` (${name})` : ""}.
    </span>
    <button onclick={() => faders(null)}>Volver a LR</button>
  </p>
{/if}

{#if groups.picking || gang}
  <p class="sending" role="status">
    <span>
      {#if gang === 0}
        Toca las tiras que quieras mover juntas.
      {:else}
        {gang === 1 ? "1 canal elegido" : `${gang} canales elegidos`}: mueve uno y se mueven
        todos. Se sueltan al terminar.
      {/if}
    </span>
    <button onclick={() => void groups.release()}>Soltar</button>
  </p>
{/if}

{#if open}
  <div class="sending">
    <strong>{open.name}, {open.members.length} canales</strong>
    <span class="actions">
      <button onclick={() => (editing = open.id)}>Editar grupo</button>
      <button onclick={() => (nav.group = null)}>Todos los grupos</button>
    </span>
  </div>
{/if}

{#if edited}
  <GroupEditor group={edited} onclose={() => (editing = null)} />
{/if}

<div class="row">
  <!-- Una seccion nueva por capa, para que cada una recuerde su posicion. -->
  {#key nav.layer}
    <section
      class="strips"
      onwheel={wheel}
      onscroll={(e) => (nav.scroll[nav.layer] = e.currentTarget.scrollLeft)}
      {@attach (node) => {
        node.scrollLeft = nav.scroll[nav.layer] ?? 0;
      }}
    >
      {#if listing}
        {#each groups.all as group (group.id)}
          <GroupStrip {group} onedit={() => (editing = group.id)} />
        {/each}
        <div class="empty">
          {#if !groups.all.length}
            <p class="muted-text">Un grupo mueve varios canales a la vez.</p>
          {/if}
          <button onclick={() => (editing = groups.add())}>Nuevo grupo</button>
        </div>
      {/if}
      {#each listing ? [] : strips as channel (channel.id)}
        <ChannelStrip {channel} to={nav.sendTo} />
      {:else}
        {#if listing}
          <!-- La lista de grupos ya esta arriba. -->
        {:else if nav.layer === "groups"}
          <p class="muted-text">Este grupo no tiene canales: edítalo para elegirlos.</p>
        {:else if nav.layer === "mine"}
          <div class="empty">
            <p class="muted-text">«Mi capa» está vacía.</p>
            <button onclick={() => nav.go("settings")}>Elegir canales en Ajustes</button>
          </div>
        {:else}
          <p class="muted-text">La mesa no ha respondido por estas tiras.</p>
        {/if}
      {/each}
    </section>
  {/key}
  {#if narrow.current && master}
    <div class="master">
      <ChannelStrip channel={master} />
    </div>
  {/if}
</div>

<style>
  .tools {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 10px;
  }
  .tools + :global(.panorama) {
    margin-bottom: 10px;
  }
  .destination {
    display: flex;
    align-items: center;
    gap: 8px;
    max-width: 100%;
  }
  /* Las capas y los destinos se desplazan si no caben. */
  .tools > .segmented,
  .destination {
    max-width: 100%;
  }
  .tools > .segmented,
  .destination .segmented {
    overflow-x: auto;
  }
  .sending {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-bottom: 10px;
    padding: 6px 8px 6px 14px;
    background: var(--p2);
    border-left: 4px solid var(--ac);
    border-radius: 8px;
  }
  .row {
    flex: 1;
    display: flex;
    gap: 6px;
    min-height: 0;
  }
  .strips {
    flex: 1;
    display: flex;
    gap: 4px;
    overflow-x: auto;
    overscroll-behavior-x: contain;
    min-width: 0;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .empty {
    flex: none;
    display: grid;
    gap: 10px;
    align-content: start;
    justify-items: start;
  }
  .master {
    flex: none;
    display: flex;
  }
</style>
