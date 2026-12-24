<script lang="ts">
  import { onMount } from "svelte";
  import AppShell from "./lib/components/AppShell.svelte";
  import DiscoveryView from "./lib/components/DiscoveryView.svelte";
  import LockedView from "./lib/components/LockedView.svelte";
  import RemoteView from "./lib/components/RemoteView.svelte";
  import UpdateBanner from "./lib/components/UpdateBanner.svelte";
  import { mixerClient } from "./lib/mixer-client";
  import { mixer } from "./lib/stores/mixer.svelte";
  import { nav } from "./lib/stores/nav.svelte";
  import { links } from "./lib/stores/links.svelte";
  import { server } from "./lib/stores/server.svelte";
  import { reconnectLast } from "./lib/stores/session.svelte";
  import { settings } from "./lib/stores/settings.svelte";
  import { update } from "./lib/stores/update.svelte";

  onMount(() => {
    if (mixerClient.remote) return;
    void server.watch();
    void links.restore();
    void reconnectLast();
    void update.check(true);
  });

  function unlock(): void {
    nav.monitorBus = settings.values.lockedBus;
    nav.section = "monitors";
    settings.set("lockedBus", 0);
  }
</script>

<div class="app">
  {#if mixerClient.remote}
    <RemoteView />
  {:else if mixer.connected && settings.values.lockedBus > 0}
    <LockedView
      bus={settings.values.lockedBus}
      own={settings.values.ownChannels[settings.values.lockedBus - 1]}
      locked={links.of(settings.values.lockedBus)?.mode === "exact"}
      onexit={unlock}
    />
  {:else}
    <UpdateBanner />
    {#if mixer.connected && !nav.showConnection}
      <AppShell />
    {:else}
      <DiscoveryView />
    {/if}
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
