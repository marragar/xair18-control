<script lang="ts">
  import AppShell from "./lib/components/AppShell.svelte";
  import DiscoveryView from "./lib/components/DiscoveryView.svelte";
  import { mixer } from "./lib/stores/mixer.svelte";
  import { nav } from "./lib/stores/nav.svelte";
</script>

<div class="app">
  {#if mixer.connected && !nav.showConnection}
    <AppShell />
  {:else}
    <DiscoveryView />
  {/if}
</div>

<style>
  .app {
    height: 100vh;
    height: 100dvh;
    display: flex;
    flex-direction: column;
  }
</style>
