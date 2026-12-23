import { mount } from "svelte";
import App from "./App.svelte";
// Fuentes empaquetadas: en la red de la mesa no suele haber internet.
import "@fontsource/barlow-semi-condensed/500.css";
import "@fontsource/barlow-semi-condensed/600.css";
import "@fontsource/jetbrains-mono/500.css";
import "./app.css";

const target = document.getElementById("app");
if (!target) throw new Error("falta #app en index.html");

export default mount(App, { target });
