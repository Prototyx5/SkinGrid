import { mount } from "svelte";
import App from "./App.svelte";
import "@fontsource-variable/sora";
import "./app.css";

const inField = ({ target }: Event) => target instanceof HTMLInputElement;

// Une image ou un lien se glisserait sinon jusqu'au bureau, comme depuis un site. Le texte des champs reste déplaçable.
addEventListener("dragstart", (event) => {
  if (!inField(event)) event.preventDefault();
});
// Le menu du navigateur propose d'enregistrer l'image ou de recharger la page. Dans un champ, il sert à coller.
addEventListener("contextmenu", (event) => {
  if (!inField(event)) event.preventDefault();
});

mount(App, { target: document.getElementById("app")! });
