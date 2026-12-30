import { mount } from "svelte";
import App from "./App.svelte";
import "@fontsource-variable/sora";
import "./app.css";

// Une image ou un lien se glisserait sinon jusqu'au bureau, comme depuis un site. Le texte des champs reste déplaçable.
addEventListener("dragstart", (event) => {
  if (!(event.target instanceof HTMLInputElement)) event.preventDefault();
});

mount(App, { target: document.getElementById("app")! });
