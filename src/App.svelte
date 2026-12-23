<script lang="ts">
  import { onMount, untrack } from "svelte";
  import AppShell from "./lib/components/AppShell.svelte";
  import DiscoveryView from "./lib/components/DiscoveryView.svelte";
  import LockedView from "./lib/components/LockedView.svelte";
  import { mixer } from "./lib/stores/mixer.svelte";
  import { nav } from "./lib/stores/nav.svelte";
  import { scenes } from "./lib/stores/scenes.svelte";
  import { reconnectLast } from "./lib/stores/session.svelte";
  import { settings } from "./lib/stores/settings.svelte";

  onMount(() => void reconnectLast());

  // Tambien con el dispositivo bloqueado: hay que enterarse de que cambia la escena.
  $effect(() => {
    if (mixer.connected) untrack(() => scenes.start());
  });

  function unlock(): void {
    nav.monitorBus = settings.values.lockedBus;
    nav.section = "monitors";
    settings.set("lockedBus", 0);
  }
</script>

<div class="app">
  {#key mixer.generation}
    {#if mixer.connected && settings.values.lockedBus > 0}
      <LockedView bus={settings.values.lockedBus} onexit={unlock} />
    {:else if mixer.connected && !nav.showConnection}
      <AppShell />
    {:else}
      <DiscoveryView />
    {/if}
  {/key}
</div>

<style>
  .app {
    height: 100vh;
    height: 100dvh;
    display: flex;
    flex-direction: column;
  }
</style>
