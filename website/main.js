// What the page does: which scene is where, and at what hour. scenes.js draws them.

import { SCENES, load, now, show } from "./scenes.js";

const $ = (query) => document.querySelector(query);
const calm = matchMedia("(prefers-reduced-motion: reduce)");
/** The scenes on the page, by the id of their canvas. None until the engine is there, or if it never is. */
const views = {};
/** The hour that a canvas has, by its id, where it is not the hour it is. */
const hours = {};
let chosen = "valley";

function tick() {
  const minutes = Math.floor(now() * 60);
  $("#hour").textContent = `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
}
tick();
setInterval(tick, 1000);

/** Has the day go by on a canvas, two hours a second, while the pointer or the keyboard is on `place`. */
function wind(place, canvas) {
  let since = 0;
  const on = () => place.matches(":hover, :focus-visible, :has(:focus-visible)");
  const go = () => {
    if (!calm.matches && on()) since ||= performance.now();
  };
  hours[canvas.id] = () => (since ? (now() + (performance.now() - since) / 500) % 24 : now());
  place.addEventListener("pointerenter", go);
  place.addEventListener("focusin", go);
  // Not on leaving: a finger that taps leaves a card at once, and some browsers never focus it.
  canvas.addEventListener("frame", () => {
    if (!since || on()) return;
    since = 0;
    views[canvas.id]?.redraw();
  });
}

// The window to choose a scene in.

const cards = $("#cards");
for (const { id, name, line } of SCENES) {
  const card = document.createElement("button");
  card.dataset.id = id;
  card.title = line;
  card.setAttribute("aria-pressed", id === chosen);
  card.innerHTML = `
    <span class="picture"><canvas id="card-${id}" aria-hidden="true"></canvas><svg class="glyph" aria-hidden="true"><use href="#i-check"/></svg></span>
    <b>${name}</b>`;
  card.addEventListener("click", () => choose(id));
  wind(card, card.querySelector("canvas"));
  cards.append(card);
}

const groups = [...document.querySelectorAll(".groups button")];
for (const button of groups) {
  button.addEventListener("click", () => {
    const group = button.textContent.trim();
    for (const other of groups) other.setAttribute("aria-pressed", other === button);
    $("#group").textContent = group;
    SCENES.forEach((scene, i) => (cards.children[i].hidden = group !== "All" && scene.group !== group));
  });
}

$("#toggle").addEventListener("click", () => {
  const open = $("#picker").toggleAttribute("hidden") === false;
  $("#toggle").setAttribute("aria-expanded", open);
  $("#toggle").textContent = open ? "Hide the window" : "Choose a scene";
});

/** Leaves the last picture over a canvas, and takes it away in steps. */
function fade(canvas) {
  if (calm.matches || !canvas.width) return;
  const last = document.createElement("canvas");
  last.width = canvas.width;
  last.height = canvas.height;
  last.style.imageRendering = "pixelated";
  last.setAttribute("aria-hidden", "true");
  last.getContext("2d").drawImage(canvas, 0, 0);
  canvas.after(last);
  last.animate({ opacity: [1, 0] }, { duration: 500, easing: "steps(6)" }).finished.then(() => last.remove());
}

/** Puts a scene behind the top of the page. */
function choose(id) {
  if (id === chosen) return;
  chosen = id;
  const { name } = SCENES.find((scene) => scene.id === id);
  for (const card of cards.children) card.setAttribute("aria-pressed", card.dataset.id === id);
  $("#place").textContent = name;
  $("#sky").setAttribute("aria-label", `${name}, live, at your hour`);
  if (!views.sky) return;
  fade($("#sky"));
  views.sky.set(id);
}

// The scenes out of games.

for (const button of document.querySelectorAll("[data-choose]")) {
  wind(button.parentElement, button.parentElement.querySelector("canvas"));
  button.addEventListener("click", () => {
    choose(button.dataset.choose);
    scrollTo({ top: 0 });
  });
}

// All of them.

/** How large the app draws a pixel, as `open` in src/scenes.rs has it. */
function whole(width, height) {
  const pixel = Math.min(Math.max(Math.min(height / 300, width / 190), 2), 8);
  return Math.max(Math.floor(pixel * devicePixelRatio + 0.5), 1) / devicePixelRatio;
}

function start() {
  const put = (canvas, id, options) => (views[canvas] = show(document.getElementById(canvas), id, { hour: hours[canvas], ...options }));
  put("sky", chosen, { pixel: whole });
  for (const { id } of SCENES) put(`card-${id}`, id, { pixel: 1 });
  for (const id of ["plain", "grove"]) put(`game-${id}`, id, { pixel: 2 });
  for (const { id } of document.querySelectorAll(".hours canvas")) put(id, "city", { hour: () => Number(id.slice(3)), pixel: 2.5 });
}
// Without them the page keeps its quiet colours, and everything else still works.
load().then(start, (error) => console.error("The scenes could not be loaded.", error));
