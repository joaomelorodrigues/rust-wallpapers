// The scene that new ones start from, at the hour of the slider.

import { load, show } from "./scenes.js";

const day = document.querySelector("#day");
let view;
day.addEventListener("input", () => {
  const time = `${Math.floor(day.value) % 24}:${String((day.value % 1) * 60).padStart(2, "0")}`;
  document.querySelector("#hour").textContent = time;
  day.setAttribute("aria-valuetext", time);
  view?.redraw();
});
load().then(
  () => (view = show(document.querySelector("#starter"), "starter", { hour: () => Number(day.value) })),
  (error) => console.error("The scene could not be loaded.", error),
);
