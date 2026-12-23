<script lang="ts">
  // Spec 002: las tiras de la mesa. Spec 013: franja de panorama. Spec 017: en
  // estrecho el master va a la derecha de las tiras; en ancho, en AppShell.
  import { MediaQuery } from "svelte/reactivity";
  import { mixer } from "../stores/mixer.svelte";
  import { nav } from "../stores/nav.svelte";
  import { LAYERS, layerStrips } from "../strips";
  import ChannelStrip from "./ChannelStrip.svelte";
  import Panorama from "./Panorama.svelte";

  const narrow = new MediaQuery("max-width: 699.98px");
  let panorama = $state(false);

  const strips = $derived(layerStrips(nav.layer, mixer.channels));
  const master = $derived(mixer.strip("lr"));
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
  <section class="strips">
    {#each strips as channel (channel.id)}
      <ChannelStrip {channel} />
    {:else}
      <p class="muted-text">La mesa no ha respondido por estas tiras.</p>
    {/each}
  </section>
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
    min-width: 0;
  }
  .master {
    flex: none;
    display: flex;
  }
</style>
