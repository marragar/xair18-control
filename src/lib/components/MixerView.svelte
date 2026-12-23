<script lang="ts">
  // Spec 002: las tiras de la mesa. Spec 013: franja de panorama. Spec 017: en
  // estrecho el master va a la derecha de las tiras; en ancho, en AppShell.
  import { MediaQuery } from "svelte/reactivity";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { settings } from "../stores/settings.svelte";
  import { LAYERS, layerStrips } from "../strips";
  import ChannelStrip from "./ChannelStrip.svelte";
  import Panorama from "./Panorama.svelte";

  const narrow = new MediaQuery("max-width: 699.98px");
  let panorama = $state(false);

  const strips = $derived(layerStrips(nav.layer, mixer.channels, settings.values.myLayer));
  const master = $derived(mixer.strip("lr"));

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
  {#if !narrow.current}
    <button aria-pressed={panorama} onclick={() => (panorama = !panorama)}>
      {panorama ? "Ocultar panorama" : "Ver panorama"}
    </button>
  {/if}
</div>
{#if !narrow.current && panorama}
  <Panorama channels={strips} />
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
      {#each strips as channel (channel.id)}
        <ChannelStrip {channel} />
      {:else}
        {#if nav.layer === "mine"}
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
  .empty {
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
