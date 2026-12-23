// The wasm the page runs is the tracer of crates/spectra, and reads what the page writes: node --test tools/light.test.mjs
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
  assert.deepEqual([count, hash], golden.seen, "run node tools/light.mjs after a change to the tracer");
});

test("every digit in every glass is an outline the tracer takes, and bends light", async () => {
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
    for (let i = 0; i < count; i++) assert.ok(seen[i * 6 + 4] < 360 && seen[i * 6 + 5] <= 14, `segment ${i}: ${seen.slice(i * 6, i * 6 + 6)}`);
  }
});

test("numbers that make no scene stop the tracer", async () => {
  await assert.rejects(lit([0, 0, 1, 2, 30], []), WebAssembly.RuntimeError);
  await assert.rejects(lit([], [1, 2, 3]), WebAssembly.RuntimeError);
});
