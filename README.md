# ELY NSH Shadcn

A shadcn/ui & Vercel-style component library for [NSH](https://github.com/longbridge/nsh) (Native Shell), built with a Rust core. Includes 320 primary components (from `"ely/shadcn"`), 40 aliases in `ely/aliases.tsx` (e.g. `LinkButton` is the `link` variant of `Button`), and 24 light/dark themes. Targets NSH 0.12.0. Site: https://elynsh-shadcn.elydora.com (gallery: `/gallery/`).

## Install

Requires NSH CLI 0.12.0 and Rust 1.97+. Any `nsh-*` deps in your own crates must also be 0.12.0.

1. Run in the app root to add the submodule and check out the tag (skip `git init` if already a Git repo; `nsh init` does not create one). `git add` records the tag commit in the app:
```sh
git init
git submodule add https://github.com/ELY-Open-Source/ELY-NSH-Shadcn-Components vendor/ely
git -C vendor/ely checkout v0.2.0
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
