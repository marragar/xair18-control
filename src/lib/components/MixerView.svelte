<script lang="ts">
  // Spec 002: las tiras de la mesa. Spec 013: franja de panorama.
  import { MediaQuery } from "svelte/reactivity";
  import { mixer } from "../stores/mixer.svelte";
  import ChannelStrip from "./ChannelStrip.svelte";
  import Panorama from "./Panorama.svelte";

  const narrow = new MediaQuery("max-width: 699.98px");
  let panorama = $state(false);
</script>

{#if !narrow.current}
  <div class="tools">
    <button aria-pressed={panorama} onclick={() => (panorama = !panorama)}>
      {panorama ? "Ocultar panorama" : "Ver panorama"}
    </button>
  </div>
  {#if panorama}
    <Panorama channels={mixer.channels} />
  {/if}
{/if}

<section class="strips">
  {#each mixer.channels as channel (channel.id)}
    <ChannelStrip {channel} />
  {/each}
</section>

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
  .strips {
    flex: 1;
    display: flex;
    gap: 4px;
    overflow-x: auto;
    min-height: 0;
  }
</style>
