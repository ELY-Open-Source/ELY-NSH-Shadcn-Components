import { createReadStream, existsSync, readFileSync, statSync } from "node:fs";
import { extname, join } from "node:path";
import { defineConfig, type Plugin } from "vite";

const HERE = import.meta.dirname;
const GALLERY = join(HERE, "../.nsh/out/ELY NSH Shadcn");
const TYPES: Record<string, string> = { ".html": "text/html", ".css": "text/css", ".webmanifest": "application/manifest+json", ".js": "text/javascript", ".wasm": "application/wasm", ".json": "application/json", ".png": "image/png", ".woff2": "font/woff2", ".mp4": "video/mp4", ".mp3": "audio/mpeg", ".webp": "image/webp" };

type Theme = { cssVars: Record<"light" | "dark", Record<string, unknown>> };

/** The page's text and first colors, written into its HTML: it reads and looks right before any script runs. */
function page(): Plugin {
  const variables = (roles: Record<string, unknown>) =>
    Object.entries(roles)
      .filter(([, value]) => typeof value === "string")
      .map(([name, value]) => `--${name}:${value}`)
      .join(";");
  return {
    name: "page",
    transformIndexHtml(html) {
      const copy = JSON.parse(readFileSync(join(HERE, "src/copy.json"), "utf8")) as Record<string, string>;
      // What the ring and the wheel show first, for who reads the page before it moves.
      const [{ number, name, description }] = JSON.parse(readFileSync(join(HERE, "../manifest.json"), "utf8")) as Record<string, string>[];
      const { themes } = JSON.parse(readFileSync(join(HERE, "../style/themes.json"), "utf8")) as { themes: Record<string, { name: string }> };
      Object.assign(copy, { first_number: number, first_name: name, first_description: description, first_open: copy.spectrum_open.replace("{name}", name), first_theme: themes.neutral.name });
      const { cssVars } = JSON.parse(readFileSync(join(HERE, "../crates/ely-shadcn/themes/neutral.json"), "utf8")) as Theme;
      const filled = html.replace(/\{\{(\w+)\}\}/g, (_, key: string) => {
        if (!(key in copy)) throw new Error(`no copy for ${key}`);
        return copy[key].replaceAll("&", "&amp;").replaceAll('"', "&quot;").replaceAll("<", "&lt;");
      });
      return {
        html: filled,
        tags: [
          { tag: "style", children: `:root{${variables(cssVars.light)}}:root[data-scheme=dark]{${variables(cssVars.dark)}}`, injectTo: "head-prepend" },
          { tag: "script", children: readFileSync(join(HERE, "src/side.js"), "utf8"), injectTo: "head-prepend" },
        ],
      };
    },
  };
}

/** Has the browser fetch the page's script at once, though it runs only after the first paint. */
function early(): Plugin {
  return {
    name: "early",
    transformIndexHtml: {
      order: "post",
      handler(_, { bundle, path }) {
        const script = Object.values(bundle ?? {}).find((file) => file.type === "chunk" && file.facadeModuleId?.endsWith("/src/main.ts"));
        return script && path === "/index.html" ? [{ tag: "link", attrs: { rel: "modulepreload", href: `/${script.fileName}` }, injectTo: "head" }] : [];
      },
    },
  };
}

/** The packaged gallery at /gallery/ while developing; a build has it beside the page. */
function gallery(): Plugin {
  return {
    name: "gallery",
    configureServer(server) {
      server.middlewares.use("/gallery", (request, response, next) => {
        const asked = new URL(request.originalUrl ?? "/", "http://localhost");
        // Its files are named from the folder, so the folder's slash has to be there.
        if (asked.pathname === "/gallery") return void response.writeHead(307, { Location: `/gallery/${asked.search}` }).end();
        const path = asked.pathname.slice("/gallery".length);
        const file = join(GALLERY, path === "/" ? "index.html" : path);
        if (!existsSync(file) || !statSync(file).isFile()) return next();
        response.setHeader("Content-Type", TYPES[extname(file)] ?? "application/octet-stream");
        createReadStream(file).pipe(response);
      });
    },
  };
}

export default defineConfig({
  root: HERE,
  // A file that is not there is answered with 404, as the host does, and not with the page.
  appType: "mpa",
  plugins: [page(), early(), gallery()],
  build: { outDir: "../dist", emptyOutDir: true, target: "es2024", assetsInlineLimit: 0, rolldownOptions: { input: [join(HERE, "index.html"), join(HERE, "404.html")] } },
  worker: { format: "es" },
  server: { fs: { allow: [".."] } },
});
