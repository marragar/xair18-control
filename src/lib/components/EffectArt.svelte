<script lang="ts">
  // Spec 179: el dibujo de un efecto. El SVG sale de effect-art.ts, sin nada de
  // fuera: por eso se puede insertar tal cual.
  import { effectArt } from "../effect-art";

  let { type }: { type: number } = $props();
</script>

<svg viewBox="0 0 124 56" aria-hidden="true">
  <!-- eslint-disable-next-line svelte/no-at-html-tags -->
  {@html effectArt(type)}
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    height: auto;
    aspect-ratio: 124 / 56;
  }
</style>
