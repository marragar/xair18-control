<script lang="ts">
  // Spec 002: las tiras de la mesa. Spec 013: franja de panorama. Spec 017: en
  // estrecho el master va a la derecha de las tiras; en ancho, en AppShell.
  import { MediaQuery } from "svelte/reactivity";
  import { mixer } from "../stores/mixer.svelte";
  import ChannelStrip from "./ChannelStrip.svelte";
  import Panorama from "./Panorama.svelte";

  const narrow = new MediaQuery("max-width: 699.98px");
  let panorama = $state(false);

  const strips = $derived(mixer.channels.filter((c) => c.id !== "lr"));
  const master = $derived(mixer.strip("lr"));
</script>

{#if !narrow.current}
  <div class="tools">
    <button aria-pressed={panorama} onclick={() => (panorama = !panorama)}>
      {panorama ? "Ocultar panorama" : "Ver panorama"}
    </button>
  </div>
  {#if panorama}
    <Panorama channels={strips} />
  {/if}
{/if}

<div class="row">
  <section class="strips">
    {#each strips as channel (channel.id)}
      <ChannelStrip {channel} />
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
