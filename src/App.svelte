<script lang="ts">
  import { onMount, untrack } from "svelte";
  import AppShell from "./lib/components/AppShell.svelte";
  import DiscoveryView from "./lib/components/DiscoveryView.svelte";
  import LockedView from "./lib/components/LockedView.svelte";
  import RemoteView from "./lib/components/RemoteView.svelte";
  import UpdateBanner from "./lib/components/UpdateBanner.svelte";
  import { mixerClient } from "./lib/mixer-client";
  import { alerts } from "./lib/stores/alerts.svelte";
  import { copies } from "./lib/stores/copies.svelte";
  import { mixer } from "./lib/stores/mixer.svelte";
  import { nav } from "./lib/stores/nav.svelte";
  import { scenes } from "./lib/stores/scenes.svelte";
  import { links } from "./lib/stores/links.svelte";
  import { server } from "./lib/stores/server.svelte";
  import { reconnectLast } from "./lib/stores/session.svelte";
  import { feedback } from "./lib/stores/feedback.svelte";
  import { groups } from "./lib/stores/groups.svelte";
  import { macros } from "./lib/stores/macros.svelte";
  import { settings } from "./lib/stores/settings.svelte";
  import { update } from "./lib/stores/update.svelte";

  onMount(() => {
    if (mixerClient.remote) return;
    void server.watch();
    void links.restore();
    void groups.restore();
    void reconnectLast();
    void update.check(true);
  });

  // Spec 064: no se sigue vigilando una mesa a la que ya no se esta conectado.
  $effect(() => {
    const now = mixer.connected;
    untrack(() => feedback.session(now));
  });

  // Spec 102: avisos. Ni en los moviles de los musicos ni con el dispositivo
  // bloqueado en una escucha.
  $effect(() => {
    if (!mixer.connected || mixerClient.remote || settings.values.lockedBus > 0) return;
    return untrack(() => alerts.start());
  });

  // Spec 063: las macros que se disparan solas.
  $effect(() => macros.watch());

  // Tambien con el dispositivo bloqueado: hay que enterarse de que cambia la escena.
  $effect(() => {
    // El movil de un musico no lleva escenas.
    if (mixer.connected && !mixerClient.remote) untrack(() => scenes.start());
  });

  // Spec 086: copias de la mesa cada pocos minutos.
  $effect(() => {
    const minutes = settings.values.autoCopy;
    if (!mixer.connected || mixerClient.remote || !minutes) return;
    return untrack(() => copies.every(minutes));
  });

  function unlock(): void {
    nav.monitorBus = settings.values.lockedBus;
    nav.section = "monitors";
    settings.set("lockedBus", 0);
  }
</script>

<div class="app">
  {#key mixer.generation}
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
