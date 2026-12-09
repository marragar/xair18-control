<script lang="ts">
  import DiscoveryView from "./lib/components/DiscoveryView.svelte";
  import MixerView from "./lib/components/MixerView.svelte";
  import { mixer } from "./lib/stores/mixer.svelte";
</script>

<main>
  {#if mixer.connected}
    <MixerView />
  {:else}
    <DiscoveryView />
  {/if}
</main>

<style>
  main {
    height: 100vh;
    display: flex;
    flex-direction: column;
  }
</style>
