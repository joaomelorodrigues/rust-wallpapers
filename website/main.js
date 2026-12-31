// What the page does: its clock, its buttons, and which scene goes where. scenes.js draws them.

import { SCENES, load, now, show } from "./scenes.js";

const $ = (query) => document.querySelector(query);
const calm = matchMedia("(prefers-reduced-motion: reduce)");
/** The scenes on the page, by the id of their canvas. None until the engine is there, or if it never is. */
const views = {};

/** An hour as people read it: 19.5 is 19:30. */
function clock(hour) {
  // A sum of floats can end just under its minute.
  const minutes = Math.floor(hour * 60 + 1e-6);
  return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
}

// The clocks.

let shown = "";
function tick() {
  const time = clock(now());
  if (time === shown) return;
  shown = time;
  const day = new Date().toLocaleDateString("en", { weekday: "short" });
  for (const place of document.querySelectorAll("[data-clock]")) place.textContent = `${day} ${time}`;
  $("#time").innerHTML = `It’s ${time}.<br>The valley knows.`;
}
tick();
setInterval(tick, 1000);

// The desktop, and the tabs under it.

const REST = {
  valley: "The sun crosses the sky and the lamps come on, all of it on your clock.",
  lake: "It grazes over a mountain lake, while the light goes from one end of the sky to the other.",
  dunes: "It goes over the dunes by day, and on under the stars.",
  city: "The real one, on its tower. Late at night, windows go dark as people go to bed.",
  hill: "It howls now and then, and more by night.",
};
const tabs = [...document.querySelectorAll("[role=tab]")];
let chosen = "valley";

/** Leaves the last picture over a canvas, and takes it away slowly. */
function fade(canvas) {
  if (calm.matches || !canvas.width) return;
  const last = document.createElement("canvas");
  last.width = canvas.width;
  last.height = canvas.height;
  last.className = "last on";
  last.setAttribute("aria-hidden", "true");
  last.getContext("2d").drawImage(canvas, 0, 0);
  canvas.after(last);
  last.animate({ opacity: [1, 0] }, { duration: 600, easing: "ease" }).finished.then(() => last.remove());
}

function slide() {
  const tab = tabs.find((tab) => tab.dataset.id === chosen);
  tab.parentElement.style.setProperty("--x", `${tab.offsetLeft}px`);
  tab.parentElement.style.setProperty("--w", `${tab.offsetWidth}px`);
}

function choose(id) {
  if (id === chosen) return;
  chosen = id;
  const scene = SCENES.find((scene) => scene.id === id);
  for (const tab of tabs) {
    tab.setAttribute("aria-selected", tab.dataset.id === id);
    tab.tabIndex = tab.dataset.id === id ? 0 : -1;
  }
  slide();
  for (const card of cards.children) card.setAttribute("aria-pressed", card.dataset.id === id);
  const lead = document.createElement("strong");
  lead.textContent = `${scene.line}.`;
  $("#about").replaceChildren(lead, ` ${REST[id]}`);
  $("#chosen").textContent = scene.name;
  $("#desktop").setAttribute("aria-labelledby", `tab-${id}`);
  $("#hero").setAttribute("aria-label", `${scene.name}, live, at your hour`);
  if (views.hero) {
    fade($("#hero"));
    views.hero.set(id);
  }
}

tabs.forEach((tab, i) => {
  tab.addEventListener("click", () => choose(tab.dataset.id));
  tab.addEventListener("keydown", (event) => {
    const to = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: -1 }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    const next = tabs.at(to % tabs.length);
    choose(next.dataset.id);
    next.focus();
  });
});
const sizes = new ResizeObserver(slide);
tabs.forEach((tab) => sizes.observe(tab));

/** The page takes the hue of the sky, and keeps its own lightness, so that words stay easy to read. */
function tint() {
  const [r, g, b] = views.hero.colour();
  const top = Math.max(r, g, b);
  const range = top - Math.min(r, g, b);
  if (!range) return;
  const turn = top === r ? (g - b) / range : top === g ? 2 + (b - r) / range : 4 + (r - g) / range;
  document.documentElement.style.setProperty("--hue", Math.round(turn * 60 + 360) % 360);
}

// The hour slider.

const DAY = 1440;
/** Hours a second, here and in the cards, as in the app. */
const PACE = 2;
const slider = $("#slider");
/** The hour it is held at; `null` is now. */
let held = null;
/** When the day began to go by; 0 is not. */
let since = 0;

const gone = (since) => ((performance.now() - since) / 1000) * PACE;
function dayHour() {
  if (since) return (now() + gone(since)) % 24;
  return held ?? now();
}
function readDay() {
  // Once round, it is now again.
  if (since && gone(since) >= 24) since = 0;
  const hour = dayHour();
  const time = clock(hour);
  if ($("#hour").value === time) return;
  $("#hour").value = time;
  slider.setAttribute("aria-valuetext", time);
  if (held === null) slider.value = hour * 60;
  slider.style.setProperty("--at", slider.value / DAY);
  playLabel();
}
function playLabel() {
  const away = Boolean(since) || held !== null;
  $("#play span").textContent = away ? "Back to now" : "Let the day go by";
  $("#play use").setAttribute("href", away ? "#i-back" : "#i-play");
}
slider.addEventListener("input", () => {
  since = 0;
  held = slider.value / 60;
  readDay();
  playLabel();
  views.day?.redraw();
});
$("#play").addEventListener("click", () => {
  const away = since || held !== null;
  held = null;
  since = away ? 0 : performance.now();
  readDay();
  playLabel();
  if (away) views.day?.redraw();
});
readDay();
// For when no frame says so: with the scene still, or not there.
setInterval(() => {
  readDay();
  if (since && calm.matches) views.day?.redraw();
}, 500);

// The window that covers a scene.

let covered = false;
let rest = 0;
function cover(on) {
  covered = on;
  $("#covered").classList.toggle("shut", on);
  $("#cover").textContent = on ? "Close the window" : "Open a window";
  clearTimeout(rest);
  // It rests once the window is all the way open.
  rest = setTimeout(restOrDraw, on ? 500 : 0);
}
function restOrDraw() {
  if (views.rests) views.rests.paused = covered;
  $("#state").textContent = covered ? "Resting" : "Drawing";
  $("#state").classList.toggle("resting", covered);
}
// By itself, until somebody takes over.
const alone = calm.matches ? 0 : setInterval(() => cover(!covered), 4500);
$("#cover").addEventListener("click", () => {
  clearInterval(alone);
  cover(!covered);
});

// The menu.

const pressed = (button) => button.getAttribute("aria-pressed") === "true";
function menuPause() {
  if (views["menu-scene"]) views["menu-scene"].paused = pressed($("#pause")) || !$("#again").hidden;
}
for (const button of [$("#pause"), $("#login")]) {
  button.addEventListener("click", () => {
    button.setAttribute("aria-pressed", !pressed(button));
    menuPause();
  });
}
function quit(on) {
  $("#menu-screen").classList.toggle("quit", on);
  $("#again").hidden = !on;
  menuPause();
  (on ? $("#again") : $("#quit")).focus();
}
$("#quit").addEventListener("click", () => quit(true));
$("#again").addEventListener("click", () => quit(false));

// The window to choose a scene in.

const cards = $("#cards");
for (const scene of SCENES) {
  const card = document.createElement("button");
  card.dataset.id = scene.id;
  card.setAttribute("aria-pressed", scene.id === chosen);
  card.innerHTML = `
    <span class="picture"><canvas id="card-${scene.id}" aria-hidden="true"></canvas><svg class="glyph" aria-hidden="true"><use href="#i-check"/></svg></span>
    <b>${scene.name}</b> <span>${scene.line}</span>`;
  card.addEventListener("click", () => choose(scene.id));

  let since = 0;
  card.hour = () => (since ? (now() + gone(since)) % 24 : now());
  const go = () => {
    if (!calm.matches && card.matches(":hover, :focus-visible")) since ||= performance.now();
  };
  const back = () => {
    if (!since || card.matches(":hover, :focus-visible")) return;
    since = 0;
    views[`card-${scene.id}`]?.redraw();
  };
  card.addEventListener("pointerenter", go);
  card.addEventListener("focus", go);
  // Not on leaving: a finger that taps leaves a card at once, and some browsers never focus it.
  card.querySelector("canvas").addEventListener("frame", back);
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

// The scenes.

/** The size of a pixel: `most`, or less where that leaves too few of them for a scene. */
const pixels = (most) => (width) => Math.min(most, width / 190);

function put(canvas, id, options) {
  const place = $(`#${canvas}`);
  place.addEventListener("frame", () => place.classList.add("on"), { once: true });
  views[canvas] = show(place, id, { pixel: pixels(3), ...options });
}

function start() {
  put("hero", chosen);
  $("#hero").addEventListener("frame", tint);
  put("noon", "city", { hour: () => 12 });
  put("night", "hill", { hour: () => 23 });
  put("day", "valley", { hour: dayHour });
  $("#day").addEventListener("frame", readDay);
  put("rests", "lake", { pixel: pixels(2) });
  restOrDraw();
  put("mural", "hill", { hour: () => 23, pixel: 12 });
  for (const screen of ["ultrawide", "tall", "laptop"]) put(screen, "city", { pixel: pixels(1) });
  put("menu-scene", "dunes");
  menuPause();
  SCENES.forEach(({ id }, i) => put(`card-${id}`, id, { hour: cards.children[i].hour, pixel: pixels(1) }));
}
// Without them the page keeps its quiet colours, and everything else still works.
load().then(start, (error) => console.error("The scenes could not be loaded.", error));
