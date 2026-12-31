// Checks scenes.wasm, after build.sh: node website/test.mjs
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { KINDS } from "./scenes.js";

const { instance } = await WebAssembly.instantiate(await readFile(new URL("scenes.wasm", import.meta.url)));
const { memory, open, settle, tick, close } = instance.exports;

/** A frame of an open scene, as u32 in memory order: red, green, blue, 255. */
const frame = (scene, [w, h], hour, dt) => {
  const at = tick(scene, hour, dt);
  return new Uint32Array(memory.buffer, at, w * h);
};
const SIZES = [[494, 320], [256, 160], [200, 400], [158, 354], [118, 266]];

KINDS.forEach((id, kind) => {
  for (const size of SIZES) {
    const scene = open(kind, ...size);
    const light = {};
    for (let hour = 0; hour < 24; hour += 0.5) {
      settle(scene, hour);
      const pixels = frame(scene, size, hour, 3.7);
      assert(pixels.every((p) => p >>> 24 === 255), `a hole in ${id} at ${hour} on ${size}`);
      light[hour] = pixels.reduce((sum, p) => sum + (p & 255) + ((p >> 8) & 255) + ((p >> 16) & 255), 0);
    }
    assert(light[12] > light[3] * 2, `${id} is no brighter at noon than at 3:00 on ${size}`);
    close(scene);
  }
});

// The same picture as the test `the_valley_is_still_the_same_picture` of the app.
const valley = open(0, 494, 320);
settle(valley, 12.6);
const sum = frame(valley, [494, 320], 12.6, 0).reduce((sum, p) => (Math.imul(sum, 31) + p) >>> 0, 0);
assert.equal(sum, 516115157);
close(valley);

// What is closed gives its memory back.
const round = () => KINDS.forEach((_, kind) => {
  const scene = open(kind, 494, 320);
  tick(scene, 20, 0);
  close(scene);
});
for (let i = 0; i < 5; i++) round();
const before = memory.buffer.byteLength;
for (let i = 0; i < 100; i++) round();
assert.equal(memory.buffer.byteLength, before, "memory grows as scenes open and close");

// The code that create.html shows is in the scene that people get.
const starter = await readFile(new URL("../examples/new/starter.rs", import.meta.url), "utf8");
const page = await readFile(new URL("create.html", import.meta.url), "utf8");
const shown = [...page.matchAll(/<pre class="rust"[^>]*><code>(.*?)<\/code>/gs)].flatMap((part) => part[1].split("\n"));
assert(shown.length > 10);
for (const line of shown) {
  const code = line.replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&").trim();
  assert(starter.includes(code), `create.html shows what is not in starter.rs: ${code}`);
}

console.log(`${KINDS.length} scenes are fine`);
