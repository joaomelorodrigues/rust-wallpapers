// What the page does: which scene is behind it, and at what hour. scenes.js draws them.

import { SCENES, load, now, show } from "./scenes.js";

const $ = (query) => document.querySelector(query);
const calm = matchMedia("(prefers-reduced-motion: reduce)");
/** The scenes on the page, by the id of their canvas. None until the engine is there, or if it never is. */
const views = {};
let chosen = "valley";

/** An hour as people read it: 19.5 is 19:30. */
function clock(hour) {
  // A sum of floats can end just under its minute.
  const minutes = Math.floor(hour * 60 + 1e-6);
  return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}`;
}

function tick() {
  const text = `It’s ${clock(now())}. Give your desktop a\u00a0sky.`;
  if ($("#time").textContent !== text) $("#time").textContent = text;
}
tick();
setInterval(tick, 1000);

// The day that goes by behind the page.

const chapters = [...document.querySelectorAll("[data-chapter]")];
const work = $(".work");
let chapter = chapters[0];
let behind = chosen;
let frames = 0;

/** The hour behind the page: now at the top, and further down that of the chapter, by how far it is read. */
function hour() {
  const { from, to } = chapter.dataset;
  if (!from) return now();
  // Whoever wants things to stand still gets one hour for each chapter.
  const { top, height } = chapter.getBoundingClientRect();
  const read = calm.matches ? 0.5 : Math.min(Math.max((innerHeight / 2 - top) / height, 0), 1);
  return (Number(from) + (to - from) * read) % 24;
}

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

function follow() {
  const before = chapter;
  chapter = chapters.findLast((one) => one.getBoundingClientRect().top <= innerHeight / 2) ?? chapters[0];
  const place = chapter.dataset.chapter === "now" ? chosen : chapter.dataset.chapter;
  const scene = SCENES.find(({ id }) => id === place);
  if (place !== behind) {
    if (views.sky) fade($("#sky"));
    behind = place;
    views.sky?.set(place);
    $("#sky").setAttribute("aria-label", `${scene.name}, live`);
  } else if (chapter !== before) views.sky?.redraw();
  $("#hour").textContent = clock(hour());
  $("#place").textContent = scene.name;

  const { top, bottom } = work.getBoundingClientRect();
  const covered = top <= 0 && bottom >= $(".stage").offsetHeight;
  work.classList.toggle("covers", covered);
  if (views.sky && views.sky.paused !== covered) views.sky.paused = covered;
  $("#state").textContent = covered ? "Resting" : "Drawing";
  $("#state").classList.toggle("busy", !covered);
}
$(".hour").classList.add("on");
addEventListener("scroll", follow, { passive: true });
addEventListener("resize", follow);
setInterval(follow, 1000);
follow();

$("#sky").addEventListener("frame", () => ($("#frames").textContent = (++frames).toLocaleString("en")));

const dock = [...document.querySelectorAll(".dock button")];
for (const button of dock) button.addEventListener("click", () => choose(button.dataset.id));

/** Puts a scene behind the top of the page, and behind its end. */
function choose(id) {
  chosen = id;
  for (const button of [...dock, ...cards.children]) button.setAttribute("aria-pressed", button.dataset.id === id);
  $("#chosen").textContent = SCENES.find((scene) => scene.id === id).name;
  views.end?.set(id);
  follow();
}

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

  // Two hours a second, from when it was pointed at.
  let since = 0;
  card.hour = () => (since ? (now() + (performance.now() - since) / 500) % 24 : now());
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

/** How large the app draws a pixel, as `open` in src/scenes.rs has it. */
function whole(width, height) {
  const pixel = Math.min(Math.max(Math.min(height / 300, width / 190), 2), 8);
  return Math.max(Math.floor(pixel * devicePixelRatio + 0.5), 1) / devicePixelRatio;
}

function start() {
  const put = (canvas, id, options) => (views[canvas] = show($(`#${canvas}`), id, options));
  put("sky", behind, { hour, pixel: whole });
  put("end", chosen, { pixel: whole });
  SCENES.forEach(({ id }, i) => put(`card-${id}`, id, { hour: cards.children[i].hour, pixel: 1 }));
  follow();
}
// Without them the page keeps its quiet colours, and everything else still works.
load().then(start, (error) => console.error("The scenes could not be loaded.", error));
