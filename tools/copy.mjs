// Moves gallery copy to and from the writer: node tools/copy.mjs dump GROUP | node tools/copy.mjs apply GROUP reply.json (null drops a key).
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const [action, group, reply] = process.argv.slice(2);
const file = fileURLToPath(new URL(`../gallery/copy/${group}.ts`, import.meta.url));
const text = readFileSync(file, "utf8");
const name = group === "shared" ? "shared" : "copy";
const start = text.indexOf(`export const ${name} = {`) + `export const ${name} = `.length;
const end = text.indexOf("\n};", start) + 2;
const tree = new Function("shared", `return (${text.slice(start, end)})`)({});

const flat = (node, path = []) => Object.entries(node).flatMap(([key, value]) => (typeof value === "string" ? [[[...path, key].join("."), value]] : flat(value, [...path, key])));

function put(path, value) {
  const keys = path.split(".");
  const last = keys.pop();
  const parents = [tree];
  for (const key of keys) parents.push((parents.at(-1)[key] ??= {}));
  if (value !== null) return void (parents.at(-1)[last] = value);
  delete parents.at(-1)[last];
  for (let i = keys.length - 1; i >= 0 && Object.keys(parents[i + 1]).length === 0; i--) delete parents[i][keys[i]];
}

const key = (k) => (/^[A-Za-z_$][\w$]*$/.test(k) ? k : JSON.stringify(k));
const print = (node, pad) => Object.entries(node).map(([k, v]) => `${pad}${key(k)}: ${typeof v === "string" ? JSON.stringify(v) : `{\n${print(v, `${pad}  `)}\n${pad}}`},`).join("\n");

if (action === "dump") console.log(JSON.stringify(Object.fromEntries(flat(tree)), null, 1));
else {
  for (const [path, value] of Object.entries(JSON.parse(readFileSync(reply, "utf8").replace(/^﻿/, "")))) put(path, value);
  const spread = name === "copy" && text.slice(start, end).includes("...shared") ? "  ...shared,\n" : "";
  writeFileSync(file, `${text.slice(0, start)}{\n${spread}${print(tree, "  ")}\n}${text.slice(end - 1).replace(/^\}/, "")}`);
}
