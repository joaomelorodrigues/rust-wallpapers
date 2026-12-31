// The scenes of the app, live on canvases: the same Rust, through WebAssembly.

/** Those of the app that are on the website. */
export const SCENES = [
  { id: "valley", name: "Valley", group: "Slow Life", line: "Someone's whole day by a lake" },
  { id: "plain", name: "Monado Plain", group: "Games", line: "A red sword in the wind" },
  { id: "grove", name: "Master Sword Pedestal", group: "Games", line: "An old sword in a ray of light" },
  { id: "lake", name: "Deer Lake", group: "Landscapes", line: "A deer above the water" },
  { id: "dunes", name: "Dunes", group: "Landscapes", line: "A caravan on the sand" },
  { id: "city", name: "London", group: "Cities", line: "The clock tells the time" },
  { id: "hill", name: "Wolf Hill", group: "Landscapes", line: "A wolf under a big moon" },
];

/** In the order that `open` in engine/src/lib.rs knows them by: after the others, the one that new scenes start from. */
export const KINDS = [...SCENES.map(({ id }) => id), "starter"];

/** Milliseconds, fifteen times a second. */
const FRAME = 1000 / 15;
/** The fewest rows a scene is drawn on: `LOWEST` in src/art.rs. */
const LOWEST = 156;

const views = new Set();
let engine, loading, calm;
let waiting = false;
let next = 0;

/** The hour of the day here: 19.5 is 19:30. */
export function now() {
  const d = new Date();
  return d.getHours() + d.getMinutes() / 60 + d.getSeconds() / 3600;
}

/** Fetches the engine, once however often it is called. */
export async function load() {
  loading ??= start();
  await loading;
}

/** Keeps a scene going on a canvas, until `stop`. */
export function show(canvas, id, options) {
  if (!engine) throw new Error("load() comes before show()");
  return new View(canvas, id, options);
}

async function start() {
  const file = await fetch(new URL("scenes.wasm", import.meta.url));
  if (!file.ok) throw new Error(`scenes.wasm: ${file.status}`);
  const { instance } = await WebAssembly.instantiate(await file.arrayBuffer());
  engine = instance.exports;
  calm = matchMedia("(prefers-reduced-motion: reduce)");
  calm.addEventListener("change", refresh);
  document.addEventListener("visibilitychange", refresh);
  // Standing still, one a minute, for the light.
  setInterval(() => calm.matches && refresh(), 60_000);
}

/** Every scene that is not paused starts afresh at the hour it is. */
function refresh() {
  for (const view of views) view.settled = false;
  wake();
}

function wake() {
  if (waiting) return;
  waiting = true;
  requestAnimationFrame(loop);
}

function loop(time) {
  waiting = false;
  if (time < next) return wake();
  next = Math.max(next + FRAME, time);
  // Before the drawing, so that an error in the page's own `hour` does not end the loop.
  if (!calm.matches && [...views].some((view) => view.seen && !view.paused)) wake();
  for (const view of views) view.step();
}

function kindOf(id) {
  const kind = KINDS.indexOf(id);
  if (kind < 0) throw new Error(`No scene is called ${id}`);
  return kind;
}

class View {
  /** On screen, with a size. */
  seen = false;
  /** Whoever just looked finds things under way: false until the scene did so. */
  settled = false;
  /** What is on the canvas is not what should be, even for a paused scene. */
  stale = true;
  #paused = false;
  #scene = 0;
  /** What the scene was made as, and where its last frame is. */
  #made = "";
  #pixels = 0;

  constructor(canvas, id, { hour = now, pixel = 3 } = {}) {
    this.canvas = canvas;
    this.hour = hour;
    this.kind = kindOf(id);
    canvas.style.imageRendering = "pixelated";
    this.resizes = new ResizeObserver(([{ contentRect }]) => this.#fit(contentRect, pixel));
    this.sights = new IntersectionObserver((entries) => {
      const seen = entries.at(-1).isIntersecting;
      if (seen && !this.seen) this.settled = false;
      this.seen = seen;
      this.step();
      wake();
    });
    this.resizes.observe(canvas);
    this.sights.observe(canvas);
    views.add(this);
  }

  get paused() {
    return this.#paused;
  }
  set paused(paused) {
    this.#paused = Boolean(paused);
    wake();
  }

  set(id) {
    this.kind = kindOf(id);
    this.redraw();
  }

  redraw() {
    this.at = undefined;
    this.settled = false;
    this.stale = true;
    this.step();
  }

  stop() {
    this.resizes.disconnect();
    this.sights.disconnect();
    views.delete(this);
    this.seen = false;
    this.#close();
  }

  /** The mean of the middle of the sky, clear of the trees at the sides; grey before the first frame. */
  colour() {
    if (!this.#scene) return [128, 128, 128];
    const { width, height } = this.canvas;
    const bytes = new Uint8Array(engine.memory.buffer, this.#pixels, width * height * 4);
    const sum = [0, 0, 0];
    let count = 0;
    for (let y = Math.floor(height * 0.4); y < height * 0.5; y++) {
      for (let x = Math.floor(width / 3); x < (width * 2) / 3; x++, count++) {
        for (let i = 0; i < 3; i++) sum[i] += bytes[(y * width + x) * 4 + i];
      }
    }
    return sum.map((v) => Math.round(v / count));
  }

  /** Draws the next frame, if there is one to draw. */
  step() {
    if (!this.seen || !this.size || document.hidden) return;
    const still = this.#paused || calm.matches;
    const due = this.stale || (!this.settled && !this.#paused);
    if (still && !due) return;
    this.#draw();
    this.canvas.dispatchEvent(new CustomEvent("frame"));
  }

  #fit({ width, height }, pixel) {
    const first = !this.size;
    if (!width || !height) {
      this.size = undefined;
      return;
    }
    const side = typeof pixel === "function" ? pixel(width, height) : pixel;
    const rows = Math.ceil(height / side);
    this.size = rows < LOWEST ? [Math.ceil((width * LOWEST) / height), LOWEST] : [Math.ceil(width / side), rows];
    if (this.#made !== this.#wanted()) this.stale = true;
    // A window being resized makes its scenes anew fifteen times a second at most.
    if (first) this.step();
    wake();
  }

  #wanted() {
    return [this.kind, ...this.size].join();
  }

  #draw() {
    // A paused scene keeps its hour, whatever size it gets.
    if (!this.#paused || this.at === undefined) this.at = ((this.hour() % 24) + 24) % 24;
    const [width, height] = this.size;
    const { canvas } = this;
    if (this.#made !== this.#wanted()) {
      this.#close();
      this.#scene = engine.open(this.kind, width, height);
      this.#made = this.#wanted();
      this.settled = false;
      if (canvas.width !== width) canvas.width = width;
      if (canvas.height !== height) canvas.height = height;
    }
    if (!this.settled) engine.settle(this.#scene, this.at);
    const time = performance.now();
    const dt = calm.matches ? 0 : Math.min((time - (this.drawn ?? time)) / 1000, 0.2);
    this.#pixels = engine.tick(this.#scene, this.at, dt);
    this.drawn = time;
    this.settled = true;
    this.stale = false;
    // Made anew each time: a view on the memory dies when the memory grows.
    const bytes = new Uint8ClampedArray(engine.memory.buffer, this.#pixels, width * height * 4);
    this.context ??= canvas.getContext("2d", { alpha: false });
    this.context.putImageData(new ImageData(bytes, width, height), 0, 0);
  }

  #close() {
    if (this.#scene) engine.close(this.#scene);
    this.#scene = 0;
    this.#made = "";
  }
}
