// The wasm the page runs is the tracer of crates/spectra, and reads what the page writes: node tools/light.mjs && node --test tools/light.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { GLASS, Scene } from "../site/src/light/scene.ts";

const wasm = readFileSync(new URL("../site/src/light/spectra.wasm", import.meta.url));
const golden = Object.fromEntries(
  readFileSync(new URL("../crates/spectra/golden.txt", import.meta.url), "utf8")
    .trim()
    .split("\n")
    .map((line) => line.split(" "))
    .map(([name, ...numbers]) => [name, numbers.map(Number)]),
);

/** A tracer with `shapes` in the light of `beams`. */
async function lit(shapes, beams) {
  const { exports } = (await WebAssembly.instantiate(wasm)).instance;
  exports.start(1);
  for (const [take, numbers] of Object.entries({ shapes, beams })) {
    const at = exports.input(numbers.length);
    new Float32Array(exports.memory.buffer, at, numbers.length).set(numbers);
    exports[take]();
  }
  return exports;
}

/** The segments of `count`, six numbers each. */
const segments = (exports, count) => new Uint16Array(exports.memory.buffer, exports.segments(), count * 6);

test("the page sees the golden scene as the tests of the tracer do", async () => {
  const exports = await lit(golden.shapes, golden.beams);
  exports.view(0, 100, 1000, 800);
  const count = exports.trace(2000);
  const hash = segments(exports, count).reduce((hash, part) => Math.imul(hash ^ part, 0x01000193) >>> 0, 0x811c9dc5);
  assert.deepEqual([count, hash], golden.seen);
});

test("every digit in every glass is an outline the tracer takes, and fans light out", async () => {
  for (const glass of Object.values(GLASS)) {
    const scene = new Scene();
    [..."360"].forEach((digit, i) => scene.digit(digit, 200 + i * 300, 700, 400, glass));
    scene.rectangle(100, 100, 60, 28, 8);
    scene.beam({ x: -40, y: 500, angle: 0.1, width: 40 });
    const exports = await lit(scene.shapes, scene.beams);
    exports.view(0, 0, 1200, 900);
    const count = exports.trace(3000);
    const seen = segments(exports, count);
    assert.ok(count > 6000, `${count} segments`);
    const ways = new Set();
    for (let i = 0; i < count; i++) {
      const [x0, y0, x1, y1, color, depth] = seen.subarray(i * 6, i * 6 + 6);
      assert.ok(color < 360 && depth <= 14, `segment ${i}: color ${color}, depth ${depth}`);
      // In the open; without glass all rays would keep the one way they came.
      if (depth === 0) ways.add(Math.round(Math.atan2((y1 << 16 >> 16) - (y0 << 16 >> 16), (x1 << 16 >> 16) - (x0 << 16 >> 16)) * 100));
    }
    assert.ok(ways.size > 300, `${ways.size} ways through glass ${glass}`);
  }
});

test("numbers that make no scene stop the tracer", async () => {
  await assert.rejects(lit([0, 0, 1, 2, 30], []), WebAssembly.RuntimeError);
  await assert.rejects(lit([], [1, 2, 3]), WebAssembly.RuntimeError);
});
