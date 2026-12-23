// Builds crates/spectra to site/src/light/spectra.wasm and writes its colors and how bright they are to spectrum.json: node tools/light.mjs
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("../", import.meta.url));
const OUT = fileURLToPath(new URL("../site/src/light/spectra.wasm", import.meta.url));
const COLORS = fileURLToPath(new URL("../site/src/light/spectrum.json", import.meta.url));
const FIRST = 380;
const NANOMETERS = 360;
const WASM_OPT = fileURLToPath(new URL("../node_modules/binaryen/bin/wasm-opt", import.meta.url));

const messages = execFileSync("cargo", ["build", "-p", "spectra", "--profile", "light", "--target", "wasm32-unknown-unknown", "--message-format", "json"], {
  cwd: ROOT,
  env: { ...process.env, RUSTFLAGS: "-C target-feature=+simd128" },
  stdio: ["ignore", "pipe", "inherit"],
  maxBuffer: 1 << 26,
});
const built = messages.toString().split("\n").filter(Boolean).map((line) => JSON.parse(line)).flatMap((message) => message.filenames ?? []).find((file) => file.endsWith("spectra.wasm"));
if (!built) throw new Error("cargo built no spectra.wasm");
execFileSync(process.execPath, [WASM_OPT, "-O3", "--all-features", "--strip-debug", "--strip-producers", built, "-o", OUT], { stdio: "inherit" });

// The color of each nanometer as bright as a screen shows it, for what is not drawn as light. The eye tells no hues apart past PURE, where the fitted observer is off; it only sees less.
const PURE = [420, 670];
const bytes = readFileSync(OUT);
const { exports } = (await WebAssembly.instantiate(bytes)).instance;
const at = exports.palette();
const palette = new Float32Array(exports.memory.buffer, at, NANOMETERS * 3);
const encode = (linear) => Math.round(255 * (linear <= 0.0031308 ? linear * 12.92 : 1.055 * linear ** (1 / 2.4) - 0.055));
const [colors, bright] = [[], []];
for (let nanometer = FIRST; nanometer < FIRST + NANOMETERS; nanometer++) {
  const pure = Math.min(PURE[1], Math.max(PURE[0], nanometer));
  const seen = 1 - Math.abs(nanometer - pure) / (pure === PURE[0] ? 50 : 90);
  const parts = [...palette.subarray((pure - FIRST) * 3, (pure - FIRST) * 3 + 3)];
  colors.push(`#${parts.map((part) => encode((part / Math.max(...parts)) * seen).toString(16).padStart(2, "0")).join("")}`);
  bright.push(Number(Math.max(...parts).toFixed(3)));
}
writeFileSync(COLORS, `${JSON.stringify({ pure: PURE, colors, bright })}\n`);
console.log(`site/src/light/spectra.wasm ${bytes.length} bytes`);
