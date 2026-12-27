// La web del proyecto y, en demo/, la app de verdad sobre la mesa simulada (spec 188).
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

const at = (path) => fileURLToPath(new URL(path, import.meta.url));

export default defineConfig({
  root: at("."),
  // Relativa: sirve igual en marragar.github.io/xair18-control/ que en otro sitio.
  base: "./",
  plugins: [svelte({ configFile: at("../svelte.config.js") })],
  server: { fs: { allow: [at("..")] } },
  build: {
    outDir: at("dist"),
    emptyOutDir: true,
    rollupOptions: { input: { index: at("index.html"), demo: at("demo/index.html") } },
  },
});
