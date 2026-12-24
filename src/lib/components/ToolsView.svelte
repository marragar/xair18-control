<script lang="ts">
  // "Herramientas", una a la vez: copiar escuchas (spec 060), lista del concierto
  // (spec 081), tempo para el delay (spec 082), que ha cambiado desde la escena
  // (spec 085), copias y registro (spec 086), hoja de escenario (spec 087) y
  // GainAssist (spec 059).
  import AutoEqCard from "./AutoEqCard.svelte";
  import AutomixCard from "./AutomixCard.svelte";
  import ClashCard from "./ClashCard.svelte";
  import ConcertList from "./ConcertList.svelte";
  import CopiesCard from "./CopiesCard.svelte";
  import CopyMixes from "./CopyMixes.svelte";
  import DifferencesCard from "./DifferencesCard.svelte";
  import FeedbackCard from "./FeedbackCard.svelte";
  import GainAssistCard from "./GainAssistCard.svelte";
  import GainGuideCard from "./GainGuideCard.svelte";
  import JournalCard from "./JournalCard.svelte";
  import MacrosCard from "./MacrosCard.svelte";
  import StageSheetCard from "./StageSheetCard.svelte";
  import SurroundCard from "./SurroundCard.svelte";
  import TempoCard from "./TempoCard.svelte";
  import VirtualCheckCard from "./VirtualCheckCard.svelte";
  import WatchCard from "./WatchCard.svelte";
  import { nav, type ToolId } from "../stores/nav.svelte";

  const GROUPS: { title: string; tools: { id: ToolId; label: string }[] }[] = [
    {
      title: "Sonido",
      tools: [
        { id: "feedback", label: "Detector de acoples" },
        { id: "gains", label: "Ganancias guiadas" },
        { id: "clashes", label: "Choques de frecuencias" },
        { id: "autoeq", label: "Auto EQ de sala" },
      ],
    },
    {
      title: "Escuchas y mezcla",
      tools: [
        { id: "copy", label: "Copiar y enlazar escuchas" },
        { id: "gainassist", label: "GainAssist" },
        { id: "automix", label: "Automezcla de voces" },
        { id: "surround", label: "Panorama surround" },
      ],
    },
    {
      title: "Durante el concierto",
      tools: [
        { id: "concert", label: "Lista del concierto" },
        { id: "tempo", label: "Tempo para el delay" },
        { id: "macros", label: "Macros" },
        { id: "watch", label: "Vigilante" },
      ],
    },
    {
      title: "Antes y después",
      tools: [
        { id: "virtual", label: "Prueba sin músicos" },
        { id: "differences", label: "Qué ha cambiado" },
        { id: "copies", label: "Copias y registro" },
        { id: "sheet", label: "Hoja de escenario" },
      ],
    },
  ];
</script>

<section class="tools">
  <nav class="card" aria-label="Herramientas">
    {#each GROUPS as group (group.title)}
      <div class="group">
        <h2 class="muted-text">{group.title}</h2>
        {#each group.tools as tool (tool.id)}
          <button aria-current={nav.tool === tool.id ? "page" : undefined} onclick={() => (nav.tool = tool.id)}>
            {tool.label}
          </button>
        {/each}
      </div>
    {/each}
  </nav>

  <div class="panel">
    {#if nav.tool === "feedback"}
      <FeedbackCard />
    {:else if nav.tool === "clashes"}
      <ClashCard />
    {:else if nav.tool === "gains"}
      <GainGuideCard />
    {:else if nav.tool === "autoeq"}
      <AutoEqCard />
    {:else if nav.tool === "copy"}
      <CopyMixes />
    {:else if nav.tool === "gainassist"}
      <GainAssistCard />
    {:else if nav.tool === "automix"}
      <AutomixCard />
    {:else if nav.tool === "surround"}
      <SurroundCard />
    {:else if nav.tool === "concert"}
      <ConcertList />
    {:else if nav.tool === "virtual"}
      <VirtualCheckCard />
    {:else if nav.tool === "watch"}
      <WatchCard />
    {:else if nav.tool === "macros"}
      <MacrosCard />
    {:else if nav.tool === "tempo"}
      <TempoCard />
    {:else if nav.tool === "differences"}
      <DifferencesCard />
    {:else if nav.tool === "sheet"}
      <StageSheetCard />
    {:else}
      <CopiesCard />
      <JournalCard />
    {/if}
  </div>
</section>

<style>
  .tools {
    flex: 1;
    display: grid;
    grid-template-columns: 240px minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    gap: 10px;
    min-height: 0;
  }
  nav {
    display: grid;
    align-content: start;
    gap: 12px;
    overflow-y: auto;
  }
  .group {
    display: grid;
    gap: 4px;
  }
  h2 {
    font-weight: 600;
  }
  nav button {
    min-height: 44px;
    text-align: left;
  }
  nav button[aria-current] {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
  .panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-width: 900px;
    overflow-y: auto;
  }
  .panel > :global(*) {
    flex: none;
  }
  @media (max-width: 699.98px) {
    .tools {
      display: flex;
      flex-direction: column;
    }
    /* En una fila que se desplaza, para no llenar la pantalla con el menu. */
    nav {
      display: flex;
      flex: none;
      gap: 4px;
      padding: 6px;
      overflow-x: auto;
    }
    .group {
      display: contents;
    }
    h2 {
      display: none;
    }
    nav button {
      flex: none;
      white-space: nowrap;
    }
    .panel {
      flex: 1;
      min-height: 0;
    }
  }
</style>
