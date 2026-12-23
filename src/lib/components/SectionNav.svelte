<script lang="ts">
  import { BOTTOM_SECTIONS, MORE_SECTIONS, SECTIONS, SIDEBAR_SECTIONS } from "../sections";
  import type { SectionId } from "../sections";
  import { nav } from "../stores/nav.svelte";
  import Icon from "./Icon.svelte";

  let { current, bottom }: { current: SectionId; bottom: boolean } = $props();

  let items = $derived(bottom ? BOTTOM_SECTIONS : SIDEBAR_SECTIONS);
  // En la barra inferior, "Mas" sigue marcada dentro de sus secciones (RF-6).
  let marked = $derived<SectionId>(bottom && MORE_SECTIONS.includes(current) ? "more" : current);
</script>

<nav aria-label="Secciones" class={{ bottom }}>
  {#each items as id (id)}
    <button
      aria-current={id === marked ? (id === current ? "page" : "true") : undefined}
      onclick={() => nav.go(id)}
    >
      <Icon path={SECTIONS[id].icon} />
      {SECTIONS[id].title}
    </button>
  {/each}
</nav>

<style>
  nav {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 3px;
    width: 96px;
    min-height: 0;
    overflow-y: auto;
    padding: 8px 5px;
    background: var(--p);
    border-top: 1px solid var(--ln);
  }
  nav.bottom {
    flex-direction: row;
    gap: 2px;
    width: 100%;
    overflow: visible;
    padding: 5px 6px max(8px, env(safe-area-inset-bottom));
  }
  button {
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    width: 100%;
    min-height: 62px;
    padding: 4px 2px;
    background: transparent;
    color: var(--mu);
    font-size: 14px;
  }
  .bottom button {
    flex: 1 1 0;
    min-width: 0;
    min-height: 52px;
  }
  button[aria-current] {
    background: var(--p3);
    color: var(--tx);
  }
</style>
