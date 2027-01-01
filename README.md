# ELY NSH Shadcn

A shadcn/ui & Vercel-style component library for [NSH](https://github.com/longbridge/nsh) (Native Shell), built with a Rust core. Includes 320 primary components (from `"ely/shadcn"`), 40 aliases in `ely/aliases.tsx` (e.g. `LinkButton` is the `link` variant of `Button`), and 24 light/dark themes. Targets NSH 0.12.0. Site: https://elynsh-shadcn.elydora.com (gallery: `/gallery/`).

## Install

Requires NSH CLI 0.12.0 and Rust 1.97+ (needed on your dev machine and CI even if your app has no Rust crate of its own). Any `nsh-*` deps in your own crates must also be 0.12.0.

### From crates.io

The `ely-nsh-shadcn` crate ships the 320 primary components, 24 themes, and the Geist font. It does not include the 40 aliases (`ely/aliases.tsx`) or the gallery; each alias is a primary component with a `variant` prop (for example, `LinkButton` is `<Button variant="link">`).

1. Run in the app root (adds `ely-nsh-shadcn` to `dependencies` in `nsh.json`; no submodule or `tsconfig.json` change is needed):
```sh
nsh add ely-nsh-shadcn
```
2. Import from `"ely/shadcn"` and await `Themes.set(...)` before `mount` (required before the first render; without a theme from this library—or without awaiting `Themes.set`—components that read theme tokens such as `variant="destructive"` crash):
```tsx
import { mount, View } from "nsh";
import { Button, Themes } from "ely/shadcn";

await Themes.set("neutral");
mount(() => (
  <View class="flex-1 bg-background">
    <Button label="Delete" variant="destructive" />
  </View>
));
```
3. Alternatively, copy `crates/ely-shadcn/themes/neutral.json` from this repository into your app (for example `theme.json`) and set `"theme": "theme.json"` in `nsh.json`. Afterward, call `Themes.set(id)` at any time to switch themes (`Themes.list()` returns all 24).

### From Git submodule

Use the submodule setup if you want the 40 aliases in `ely/aliases.tsx` or need to modify the source.

1. Run in the app root to add the submodule and check out the tag (skip `git init` if already a Git repo; `nsh init` does not create one). `git add` records the tag commit in the app:
```sh
git init
git submodule add https://github.com/ELY-Open-Source/ELY-NSH-Shadcn-Components vendor/ely
git -C vendor/ely checkout v0.3.0
git add vendor/ely
```
2. Add two entries to `nsh.json` (`themes/` has 24 themes; change the filename to switch):
```json
"rust": ["vendor/ely/crates/ely-shadcn"],
"theme": "vendor/ely/crates/ely-shadcn/themes/neutral.json"
```
3. Exclude `vendor` in `tsconfig.json`, or `nsh check` checks the submodule website code and fails:
```json
"exclude": ["vendor"]
```
4. Import components (example assumes `App.tsx` is at the app root):
```tsx
import { Button } from "ely/shadcn";
import { LinkButton } from "./vendor/ely/ely/aliases";
```

## Related ELY Libraries

| Library | Crates | Framework | Style & Scope | TSX Import | Repository |
| --- | --- | --- | --- | --- | --- |
| ELY NSH Shadcn | `ely-nsh-shadcn` | NSH | shadcn/ui & Vercel style, 320 primary components | `"ely/shadcn"` | [ELY-NSH-Shadcn-Components](https://github.com/ELY-Open-Source/ELY-NSH-Shadcn-Components) |
| ELY NSH UI | `ely-nsh-ui`, `ely-nsh-base`, 20 `ely-nsh-<domain>` | NSH | Orthographic industrial style, 2640 components (including 44 TSX aliases) | `"ely/ui"`, `"ely/<domain>"` | [ELY-NSH-Components](https://github.com/ELY-Open-Source/ELY-NSH-Components) |
| ELY GPUI | `ely-gpui-component` | GPUI (not NSH) | GPUI desktop components | — | [Ely-GPUI-Components](https://github.com/ELY-Open-Source/Ely-GPUI-Components) |

ELY NSH Shadcn and ELY NSH UI are independent and do not depend on each other. Use only one NSH library per app: themes are app-wide, and rendering an ELY NSH UI button after setting a theme from this library crashes due to missing color tokens.
