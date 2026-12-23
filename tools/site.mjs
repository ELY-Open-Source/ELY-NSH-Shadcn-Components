// Builds the website into dist/, with the packaged gallery at /gallery/: node tools/site.mjs [--keep-gallery]
import { execFileSync } from "node:child_process";
import { cpSync, existsSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("../", import.meta.url));
const GALLERY = join(ROOT, ".nsh/out/ELY NSH Shadcn");
const DIST = join(ROOT, "dist");
/** The largest file the host takes. */
const MOST = 25 * 1024 * 1024;

const run = (command, ...args) => execFileSync(command, args, { cwd: ROOT, stdio: "inherit" });

if (!process.argv.includes("--keep-gallery") || !existsSync(GALLERY)) run("nsh", "package", "--target", "web", ".");
run(process.execPath, join(ROOT, "tools/light.mjs"));
run(process.execPath, join(ROOT, "node_modules/vite/bin/vite.js"), "build", "--config", "site/vite.config.ts");
// The host compresses by itself.
cpSync(GALLERY, join(DIST, "gallery"), { recursive: true, filter: (path) => !/\.(br|gz)$/.test(path) });

// Files named after their content never change; pages ask again each time.
const KEEP = "  Cache-Control: public, max-age=31536000, immutable\n";
writeFileSync(join(DIST, "_headers"), ["/assets/*", "/gallery/*.js", "/gallery/*.wasm", "/gallery/*.css", "/gallery/*.woff2", "/gallery/*.png"].map((path) => `${path}\n${KEEP}`).join("\n"));

const files = readdirSync(DIST, { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile()).map((entry) => join(entry.parentPath, entry.name));
const heavy = files.filter((file) => statSync(file).size > MOST);
if (heavy.length > 0) throw new Error(`the host takes no file over ${MOST} bytes: ${heavy.join(", ")}`);
console.log(`dist: ${files.length} files, ${(files.reduce((sum, file) => sum + statSync(file).size, 0) / 1e6).toFixed(1)} MB`);
