<script lang="ts">
  // Spec 067: barra superior, navegacion y la seccion elegida.
  import { MediaQuery } from "svelte/reactivity";
  import { SECTIONS } from "../sections";
  import type { SectionId } from "../sections";
  import { mixer } from "../stores/mixer.svelte";
  import { runShortcut } from "../stores/keyboard.svelte";
  import { nav } from "../stores/nav.svelte";
  import ChannelStrip from "./ChannelStrip.svelte";
  import ChannelView from "./ChannelView.svelte";
  import MetersView from "./MetersView.svelte";
  import EffectsView from "./EffectsView.svelte";
  import MixerView from "./MixerView.svelte";
  import MonitorView from "./MonitorView.svelte";
  import MusiciansView from "./MusiciansView.svelte";
  import MoreView from "./MoreView.svelte";
  import PendingView from "./PendingView.svelte";
  import ScenesView from "./ScenesView.svelte";
  import RoutingView from "./RoutingView.svelte";
  import SectionNav from "./SectionNav.svelte";
  import SettingsView from "./SettingsView.svelte";
  import ToolsView from "./ToolsView.svelte";
  import TopBar from "./TopBar.svelte";

  const narrow = new MediaQuery("max-width: 699.98px");

  // "Mas" solo existe en estrecho: al ensanchar se vuelve a la mezcla.
  let current = $derived<SectionId>(
    !narrow.current && nav.section === "more" ? "mix" : nav.section,
  );

  // Spec 017: en ancho, el master queda fijo a la derecha en todas las secciones.
  const master = $derived(mixer.strip("lr"));
</script>

<svelte:window onkeydown={runShortcut} />

<TopBar title={SECTIONS[current].title} />

<div class={["body", { narrow: narrow.current }]}>
  {#if !narrow.current}
    <SectionNav {current} bottom={false} />
  {/if}

  <main>
    {#if current === "mix"}
      <MixerView />
    {:else if current === "channel"}
      <ChannelView />
    {:else if current === "monitors"}
      <MonitorView />
    {:else if current === "meters"}
      <MetersView />
    {:else if current === "scenes"}
      <ScenesView />
    {:else if current === "effects"}
      <EffectsView />
    {:else if current === "routing"}
      <RoutingView />
    {:else if current === "musicians"}
      <MusiciansView />
    {:else if current === "tools"}
      <ToolsView />
    {:else if current === "settings"}
      <SettingsView />
    {:else if current === "more"}
      <MoreView />
    {:else}
      <PendingView />
    {/if}
  </main>

  {#if !narrow.current && master}
    <aside aria-label="Principal">
      <ChannelStrip channel={master} />
    </aside>
  {/if}

  {#if narrow.current}
    <SectionNav {current} bottom={true} />
  {/if}
</div>

<style>
  .body {
    flex: 1;
    display: flex;
    min-height: 0;
  }
  .narrow {
    flex-direction: column;
  }
  main {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    padding: 12px;
  }
  aside {
    flex: none;
    display: flex;
    width: 116px;
    padding: 12px 12px 12px 0;
  }
  aside > :global(.strip) {
    flex: 1;
  }
  .narrow main {
    padding: 8px;
  }
</style>
