// Writes gallery/reference.json, each component's example code and props: node tools/reference.mjs [--check], after `nsh check` wrote the types.
import { globSync, readFileSync, writeFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { fileURLToPath } from "node:url";
import prettier from "prettier";
import * as typescript from "prettier/plugins/typescript";

const ROOT = new URL("../", import.meta.url);
const OUT = new URL("gallery/reference.json", ROOT);
const TYPES = ".nsh/types/ely/shadcn.d.ts";
const CRATE = "crates/ely-shadcn/src";
const WIDTH = 88;
const LONGEST_UNION = 12;
const FUNCTIONS = new Set(["ArrowFunctionExpression", "FunctionDeclaration", "FunctionExpression"]);
const read = (path) => readFileSync(new URL(path, ROOT), "utf8").replaceAll("\r\n", "\n");

registerHooks({ resolve: (name, context, next) => next(name === "./shared" ? "./shared.ts" : name, context) });

/** The syntax nodes directly inside `node`, in source order. */
const children = (node) =>
  Object.entries(node)
    .filter(([key]) => !["loc", "range", "comments", "tokens"].includes(key))
    .flatMap(([, value]) => value)
    .filter((child) => typeof child?.type === "string" && child.range)
    .sort((a, b) => a.range[0] - b.range[0]);

const identifiers = (node) => (node.type === "Identifier" ? [node.name] : children(node).flatMap(identifiers));
const isGroup = (value) => typeof value === "object" && !Array.isArray(value);

/** The path a demo imports from, as seen from the root of the repository. */
function rooted(path) {
  if (!path.startsWith(".")) return path;
  const { pathname, search } = new URL(path, "file:///gallery/demos/");
  return `.${pathname}${search}`;
}

/** The text a string literal in `code` holds, or undefined for other code. */
function literal(code) {
  if (!/^"(?:[^"\\]|\\.)*"$/.test(code)) return undefined;
  return JSON.parse(code);
}

/** A string of fixed parts and `{ code }` parts: a plain literal while every part is fixed. */
function template(parts) {
  if (parts.every((part) => typeof part === "string")) return JSON.stringify(parts.join(""));
  return `\`${parts.map((part) => (typeof part === "string" ? part.replace(/[\\`]|\$(?=\{)/g, "\\$&") : `\${${part.code}}`)).join("")}\``;
}

/** A demo as an app would write it: the copies in place, each under the name it is imported by, no import from the gallery, each section a comment. */
export function standalone(source, copies) {
  const slice = (node) => source.slice(...node.range);

  const value = (node, names) => {
    if (node.type === "Literal") return ["string", "number"].includes(typeof node.value) ? node.value : undefined;
    if (node.type === "Identifier") return names.get(node.name);
    if (node.type === "MemberExpression") {
      const [object, key] = [value(node.object, names), node.computed ? value(node.property, names) : node.property.name];
      return typeof object === "object" && key !== undefined && Object.hasOwn(object, key) ? object[key] : undefined;
    }
    if (node.type === "CallExpression" && node.callee.type === "MemberExpression" && node.callee.property.name === "split") {
      const text = value(node.callee.object, names);
      return typeof text === "string" ? text.split(value(node.arguments[0], names)) : undefined;
    }
    return undefined;
  };
  const part = (node, names) => {
    const found = value(node, names);
    return found === undefined || typeof found === "object" ? { code: render(node, names) } : String(found);
  };
  const filled = (node, names) => {
    const [text, values] = [value(node.arguments[0], names), new Map(node.arguments[1].properties.map((p) => [p.key.name, p.value]))];
    if (typeof text !== "string") throw new Error(`fill of a text that is not in the copy: ${slice(node)}`);
    return template(text.split(/\{(\w+)\}/).map((piece, i) => (i % 2 ? part(values.get(piece), names) : piece)));
  };
  const aliased = (statement, names) => {
    if (statement.type !== "VariableDeclaration") return [];
    return statement.declarations.filter((d) => d.init && isGroup(value(d.init, names))).flatMap(({ id, init }) => {
      const group = value(init, names);
      return id.type === "ObjectPattern" ? id.properties.map((p) => [p.value.name, group[p.key.name]]) : [[id.name, group]];
    });
  };
  const scoped = (body, names) => {
    const inner = new Map(names);
    for (const statement of body.filter((s) => s.type === "VariableDeclaration")) {
      for (const { id } of statement.declarations) for (const name of identifiers(id)) inner.delete(name);
      for (const [name, group] of aliased(statement, inner.has("copy") ? inner : names)) inner.set(name, group);
    }
    return inner;
  };
  const around = (node, inner, names) => source.slice(node.range[0], inner.range[0]) + render(inner, names) + source.slice(inner.range[1], node.range[1]);
  const spliced = (node, names, skip = () => false) => {
    let [at, out] = [node.range[0], ""];
    for (const child of children(node)) {
      if (child.range[0] < at) continue;
      out += source.slice(at, child.range[0]) + (skip(child) ? "" : render(child, names));
      at = child.range[1];
    }
    return out + source.slice(at, node.range[1]);
  };
  const render = (node, names) => {
    const found = node.type === "Literal" ? undefined : value(node, names);
    if (found !== undefined && Object.values(copies).includes(found)) throw new Error("the whole copy is read, by a key that is not fixed");
    if (found !== undefined) return JSON.stringify(found);
    if (FUNCTIONS.has(node.type)) {
      const inner = new Map(names);
      for (const name of node.params.flatMap(identifiers)) inner.delete(name);
      return spliced(node, inner);
    }
    switch (node.type) {
      case "Program":
      case "BlockStatement": {
        const inner = scoped(node.body, names);
        return spliced(node, inner, (child) => aliased(child, inner).length > 0);
      }
      case "ImportDeclaration": {
        const from = node.source.value;
        return from.startsWith("../copy/") || from === "../section" ? "" : slice(node).replace(from, rooted(from));
      }
      case "CallExpression":
        return node.callee.name === "fill" ? filled(node, names) : spliced(node, names);
      case "TemplateLiteral":
        return template(node.quasis.flatMap((quasi, i) => [quasi.value.cooked, ...node.expressions.slice(i, i + 1).map((e) => part(e, names))]));
      case "MemberExpression":
        return node.computed ? spliced(node, names) : around(node, node.object, names);
      case "Property": {
        const known = node.shorthand ? value(node.value, names) : undefined;
        if (node.shorthand) return known === undefined ? slice(node) : `${node.key.name}: ${JSON.stringify(known)}`;
        return node.computed ? spliced(node, names) : around(node, node.value, names);
      }
      case "JSXAttribute": {
        if (node.value?.type !== "JSXExpressionContainer") return slice(node);
        const code = render(node.value.expression, names);
        const text = literal(code);
        return `${slice(node.name)}=${text !== undefined && !/["&\\\n]/.test(text) ? `"${text}"` : `{${code}}`}`;
      }
      case "JSXExpressionContainer": {
        if (node.expression.type === "JSXEmptyExpression") return slice(node);
        const code = render(node.expression, names);
        const text = literal(code);
        return text !== undefined && text === text.trim() && /^[^{}<>&\n]+$/.test(text) ? text : `{${code}}`;
      }
      case "JSXElement": {
        if (node.openingElement.name.name !== "Section") return spliced(node, names);
        const title = node.openingElement.attributes.find((a) => a.name.name === "title").value;
        const heading = value(title.expression ?? title, names);
        return `${heading === undefined ? "" : `{/* ${heading} */}`}${node.children.map((child) => render(child, names)).join("")}`;
      }
      default:
        return spliced(node, names);
    }
  };
  const tree = typescript.parsers.typescript.parse(source, { filepath: "Example.tsx" });
  return render(tree, new Map(Object.entries(copies))).replace(/^\/\*\* \d{4} [^\n]*\*\/\n/m, "");
}

async function example(name) {
  const source = read(`gallery/demos/${name}.tsx`);
  const copies = {};
  for (const [, local = "copy", file] of source.matchAll(/^import \{ copy(?: as (\w+))?(?:, \w+)* \} from "\.\.\/copy\/(\w+)";/gm)) {
    copies[local] = (await import(new URL(`gallery/copy/${file}.ts`, ROOT))).copy;
  }
  return (await prettier.format(standalone(source, copies), { filepath: "Example.tsx", printWidth: WIDTH })).trimEnd();
}

const camel = (name) => name.replace(/_(\w)/g, (_, letter) => letter.toUpperCase());
const numbers = (code) => code.replace(/\d[\d_]*(?:\.[\d_]+)?/g, (n) => String(Number(n.replaceAll("_", ""))));

/** What an optional prop of TSX `type` is while it is not given; empty for children and events. */
function fallback(type, zeros, given) {
  if (given) return numbers(given.replace(/^vec!/, ""));
  if (zeros.has(type)) return zeros.get(type);
  const known = [[/\[\]$/, "[]"], [/\| null$/, "null"], [/^string$/, '""'], [/^number$/, "0"], [/^boolean$/, "false"]];
  return known.find(([pattern]) => pattern.test(type))?.[1] ?? "";
}

/** The default of every enum and object type of the Rust `sources` and the TSX `types` made from them, as TSX writes it. */
export function defaults(sources, types) {
  const enums = sources.flatMap((text) => [...text.matchAll(/^pub enum (\w+) \{\n([\s\S]*?)^\}/gm)]);
  const members = enums.map(([, name, body]) => [name, body.match(/#\[default\]\s*(?:(?:\/\/\/|#\[)[^\n]*\n\s*)*(\w+)/)?.[1]]);
  const zeros = new Map(members.filter(([, member]) => member).map(([name, member]) => [name, `"${member[0].toLowerCase()}${member.slice(1)}"`]));
  for (const text of sources) for (const [, name, fields] of text.matchAll(/^impl Default for (\w+) \{[\s\S]*?\bSelf \{ (.*) \}$/gm)) zeros.set(name, `{ ${numbers(fields)} }`);
  for (const [, name, body] of types.matchAll(/^export interface (\w+) \{\n([\s\S]*?)^\}/gm)) {
    const fields = [...body.matchAll(/^  (\w+)\??: (.*);/gm)].map(([, field, type]) => `${field}: ${fallback(type, zeros)}`);
    if (!zeros.has(name)) zeros.set(name, `{ ${fields.join(", ")} }`);
  }
  return zeros;
}

/** `name`'s props as `[name, type, default or null when required, meaning]`, from its TSX types and the defaults in its Rust source. */
export function props(name, types, rust, zeros) {
  const unions = new Map([...types.matchAll(/^export type (\w+) = ("[^;]+);/gm)].map(([, type, union]) => [type, union]));
  const members = types.match(new RegExp(`^export interface ${name}Props\\b[^{]*\\{\\n([\\s\\S]*?)^\\}`, "m"))[1];
  const struct = rust.match(new RegExp(`pub struct ${name}Props \\{\\n([\\s\\S]*?)^\\}`, "m"))[1];
  const given = new Map([...struct.matchAll(/#\[prop\(default = (.*)\)\]\n\s*pub (\w+):/g)].map(([, code, field]) => [camel(field), code]));
  return [...members.matchAll(/\/\*\* (.*?) \*\/\n  (\w+)(\??): (.*);/g)].map(([, meaning, prop, optional, raw]) => {
    let type = raw;
    while (type !== (type = type.replace(/\((\w+(?:\[\])*)\)\[\]/g, "$1[]")));
    const union = unions.get(type);
    const shown = union && union.split(" | ").length <= LONGEST_UNION ? union : type;
    return [prop, shown, optional ? fallback(type, zeros, given.get(prop)) : null, meaning];
  });
}

async function reference() {
  const [types, entries, failures] = [read(TYPES), [], []];
  const zeros = defaults(globSync(`${CRATE}/**/*.rs`, { cwd: fileURLToPath(ROOT) }).map(read), types);
  for (const { name, source, aliasOf } of JSON.parse(read("manifest.json"))) {
    if (aliasOf) continue;
    try {
      entries.push(` ${JSON.stringify(name)}: ${JSON.stringify({ code: await example(name), props: props(name, types, read(source), zeros) })}`);
    } catch (error) {
      failures.push(`${name}: ${error.message}`);
    }
  }
  if (failures.length) throw new Error(`${failures.length} components have no reference\n${failures.join("\n")}`);
  return `{\n${entries.join(",\n")}\n}\n`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const text = await reference();
  if (!process.argv.includes("--check")) writeFileSync(OUT, text);
  else if (readFileSync(OUT, "utf8").replaceAll("\r\n", "\n") !== text) throw new Error("gallery/reference.json is stale: run node tools/reference.mjs");
}
