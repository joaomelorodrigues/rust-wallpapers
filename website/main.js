// What the page does: which scene is where, and at what hour. scenes.js draws them.

import { SCENES, load, show } from "./scenes.js";

const $ = (query) => document.querySelector(query);
const calm = matchMedia("(prefers-reduced-motion: reduce)");
/** The scenes on the page, by the id of their canvas. None until the engine is there, or if it never is. */
const views = {};
/** What gives a canvas its hour, by its id, where that is not the slider alone. */
const hours = {};
let chosen = "grove";

/** The hour of every scene here that has none of its own: that of the slider, whatever time it is. */
let hour = 10;
const day = $("#day");
day.addEventListener("input", () => {
  hour = Number(day.value);
  const time = `${Math.floor(hour) % 24}:${String((hour % 1) * 60).padStart(2, "0")}`;
  $("#hour").textContent = $("#phone-hour").textContent = time;
  day.setAttribute("aria-valuetext", time);
  views.sky?.redraw();
  views.phone?.redraw();
});
// The rest get there by themselves, except where things stand still.
day.addEventListener("change", () => Object.values(views).forEach((view) => view.redraw()));

/** Has the day go by on a canvas, two hours a second, while the pointer or the keyboard is on `place`. */
function wind(place, canvas) {
  let since = 0;
  const on = () => place.matches(":hover, :focus-visible, :has(:focus-visible)");
  const go = () => {
    if (!calm.matches && on()) since ||= performance.now();
  };
  hours[canvas.id] = () => (hour + (since && (performance.now() - since) / 500)) % 24;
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

/** Shows the window, or hides it and lets its scenes rest. */
function lay(open) {
  $("#toggle").setAttribute("aria-expanded", open);
  $("#toggle").textContent = open ? "Hide window" : "Choose a scene";
  $("#picker").classList.toggle("away", !open);
  for (const { id } of SCENES) {
    const view = views[`card-${id}`];
    if (!view) continue;
    view.paused = !open;
    if (open) view.redraw();
  }
}
const isOpen = () => $("#toggle").getAttribute("aria-expanded") === "true";
$("#toggle").addEventListener("click", () => lay(!isOpen()));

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

/** Puts a scene behind the top of the page, and on its phone. */
function choose(id) {
  if (id === chosen) return;
  chosen = id;
  const { name } = SCENES.find((scene) => scene.id === id);
  for (const card of cards.children) card.setAttribute("aria-pressed", card.dataset.id === id);
  $("#sky").setAttribute("aria-label", `${name}, live`);
  $("#phone").setAttribute("aria-label", `${name} on an Android phone, live`);
  for (const canvas of ["sky", "phone"]) {
    if (!views[canvas]) continue;
    fade($(`#${canvas}`));
    views[canvas].set(id);
  }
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
  const put = (canvas, id, options) => (views[canvas] = show(document.getElementById(canvas), id, { hour: hours[canvas] ?? (() => hour), ...options }));
  put("sky", chosen, { pixel: whole });
  put("phone", chosen, { pixel: 1 });
  for (const { id } of SCENES) put(`card-${id}`, id, { pixel: 1 });
  lay(isOpen());
  for (const id of ["grove", "plain"]) put(`game-${id}`, id, { pixel: 2 });
  for (const { id } of document.querySelectorAll(".hours canvas")) put(id, "city", { hour: () => Number(id.slice(3)), pixel: 2.5 });
}
// Without them the page keeps its quiet colours, and everything else still works.
load().then(start, (error) => console.error("The scenes could not be loaded.", error));
