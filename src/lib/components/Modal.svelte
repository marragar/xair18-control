<script lang="ts">
  // Un dialogo con titulo y "Listo".
  import type { Snippet } from "svelte";

  let { title, onclose, children }: { title: string; onclose: () => void; children: Snippet } =
    $props();
</script>

<dialog class="card" aria-label={title} {onclose} {@attach (node) => node.showModal()}>
  <header>
    <h2>{title}</h2>
    <button onclick={(e) => e.currentTarget.closest("dialog")?.close()}>Listo</button>
  </header>
  {@render children()}
</dialog>

<style>
  dialog {
    width: min(640px, calc(100vw - 24px));
    max-height: min(720px, calc(100dvh - 24px));
    overflow-y: auto;
    color: inherit;
    border: 1px solid var(--ln);
  }
  dialog[open] {
    display: grid;
    gap: 10px;
    align-content: start;
  }
  dialog::backdrop {
    background: #000a;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  dialog :global(button) {
    min-height: 44px;
  }
  dialog :global(label) {
    display: grid;
    gap: 4px;
  }
  dialog :global(h3) {
    font-weight: 600;
    margin-top: 6px;
  }
  dialog :global(footer) {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  /* Elegir entre muchos: canales, simbolos... */
  dialog :global(.choices) {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
    gap: 6px;
  }
  dialog :global(.choices button) {
    display: grid;
    justify-items: center;
    align-content: center;
    padding: 4px;
    line-height: 1.15;
  }
  dialog :global(.choices button[aria-pressed="true"]),
  dialog :global(.choices button[aria-pressed="true"]:hover:not(:disabled)) {
    background: var(--ac);
    color: var(--ink);
    font-weight: 600;
  }
</style>
