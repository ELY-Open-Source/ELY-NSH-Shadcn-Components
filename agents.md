# agents.md

定位：shadcn/ui 与 Vercel 风格的 NSH 组件库。360 个组件 = 320 个主组件 + 40 个别名，编号、名称、行为对齐上游 `ELY-NSH-Components` 的 0001–0360。MIT 许可。

## 技术栈

- NSH 0.10.1（钉死），crates.io 依赖。Rust stable（`rust-toolchain.toml`），cargo 用 https://huacnlee.github.io/cargo/。
- `crates/ely-shadcn`（包名 `ely-nsh-shadcn`）：全部组件。`behavior/` 放行为，`styled/` 放外观，`#[native_module("ely/shadcn")]` 导出给 TSX。
- `gallery/`：NSH 应用（`App.tsx`），每个主组件一个 demo。`ely/aliases.tsx` 导出 40 个别名。`App.test.tsx` 用 `nsh test` 跑。
- `gallery/reference.json`：每个组件的示例代码与 props，由 `node tools/reference.mjs` 从 demo、生成的类型和 Rust 源码写出；先跑 `nsh check .`。Node 26，pnpm。
- `style/tokens.json` 与 `style/themes.json` 是外观唯一来源，`tools/tokens.py` 生成 `tokens.rs`、`themes.rs`、`crates/ely-shadcn/themes/`；`tools/fonts.py` 生成 Geist 字体。
- `site/`：落地页，Vite 与 three.js。光由 `crates/spectra` 追踪，`node tools/light.mjs` 把它编成 `site/src/light/spectra.wasm`（不入库，`pnpm types`、`pnpm dev`、`node tools/site.mjs` 会现编）。先 `node tools/site.mjs` 构建，再 `pnpm test` 跑 `site/e2e`；`SITE=<网址> pnpm test` 测线上。
- `docs/invariants.md`：隐含不变量与保证它们的证明、测试。追踪器的证明用 `cargo kani --manifest-path crates/spectra/Cargo.toml` 跑（Linux 或 macOS）。
- `tools/`：Python 生成器与检查。`tools/ci.py` 对应 `PRD.md` §6。
- 上游仓库只读，路径 `../ELY-NSH-Components`。

## 规则

- 组件只读 `tokens.rs`，不写颜色、尺寸、时长字面量。
- 每个组件 props ≤ 8；外观只由自身 `Variant` 枚举控制。
- 用户可见文案由 writer 提供，原样写入。
- 单文件 ≤ 1000 行；注释 ≤ 1 行；不留无用代码。
- 提交信息不写署名行。
- 临时文件放 `.tmp/`，不入库。
