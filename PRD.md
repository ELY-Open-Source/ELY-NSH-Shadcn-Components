# PRD · ELY NSH Shadcn

## §1 用户需求（原文照录）

> 请基于父目录的ELY NSH组件库，再在该文件夹下做一个shadcn UI以及vercel风格的组件库，这个组件库不需要包含2640个完整的组件库，我们只需要包含ELY NSH里的那360个基础组件就可以。同时我们的网站还是要有ELY NSH那么华丽的网站，用smooth scroll, three.js, wasm等完美做出来这个全新风格的网站。域名用elynsh-shadcn.elydora.com，wrangler已经给你登录好了，你直接部署就可以，创建公开repo在GitHub ely Open source下。全程自动执行，不向我提问，不停下等我确认。展示你是一个多么出色的动态/UI/UX/动画设计师，就像这是你简历的展示卷。全力以赴。震撼我——真正展示一些人们甚至没有想到原来能够做到的能力。

追加（2026-12-23）：

> 记住，我们只取清单，我们要的是shadcn风格。
> Read this entire project and find everything that's broken, inconsistent, inefficient, or no longer needed including the outdated docs, Agents.md, etc. Fix the issues.
> make this 100x faster · delete half the codebase without breaking anything · turn every bug we've ever fixed into a property test · find all implicit invariants, formally prove them or find counterexamples
> 所有 rust 项目必须要使用 https://huacnlee.github.io/cargo/

## §2 组件库

1. 上游为同级目录 `ELY-NSH-Components`（v0.3.4），只读。
2. 组件为上游编号 0001–0360：320 个主组件加 40 个别名。编号、名称、行为与上游一致。
3. 平台为 NSH 0.10.1，核心用 Rust，TSX 从 `"ely/shadcn"` 导入。
4. 外观为 shadcn/ui 与 Vercel 风格：中性色、Geist 字体、1px 边框、小圆角、浅阴影、克制的动效。变体名用 shadcn 词汇。
5. 外观只取自 `style/tokens.json`。主题为 shadcn `cssVars` 格式，取其注册表的 24 套，每套有 light 和 dark。

## §3 网站

1. 域名 https://elynsh-shadcn.elydora.com，Cloudflare Workers 静态资源。
2. 主题：可见光 380–740 nm 宽 360 nm，360 个组件各占 1 nm。白光进，360 个组件出。
3. 落地页用 smooth scroll、three.js、WASM。真实的 WASM 组件在 3D 场景里可以操作。
4. 画廊 `/gallery/` 用 WASM 运行全部 360 个组件，每页有示例代码和 props。

## §4 范围裁剪（/hai-razor）

原则：删掉后不破坏 §1 的目标，就不留。

| 上游概念 | 结论 | 依据 |
|---|---|---|
| 0361–2640 领域组件、`tools/compose.py`、`DomainCopy` | 删 | §1 明确不要 |
| 40 个别名 | 留 | 属于 360 个之内 |
| `ely-base` 与 `ely-ui` 两个 crate | 并为一个 | 拆分只为领域 crate 复用，领域 crate 已删 |
| 行为层（`nsh_base`、`behavior/`）、无障碍、触控目标 | 留 | 交互正确性在这里 |
| `tokens.json` → `tokens.rs`、主题生成器 | 留，换内容 | 组件只读 token，换皮靠它 |
| 十套工业风主题 | 换 | 换成 shadcn 24 套 |
| Omarchy 主题跟随、`ELY_SCALE`、可选 feature | 删 | 上游专有需求，§1 未提 |
| 相似度扫描、设备帧测、六平台快照 | 删 | 服务于 2640 个组件的合并与上游验收 |
| `manifest.json` | 留 | 画廊、网站和验收的数据源 |
| 组件说明、示例代码、props 表 | 新增 | shadcn 文档的基本形态，没有它开发者用不了 |

## §5 架构决定（/senior-architect）

| # | 决定 | 备选 | 理由 |
|---|---|---|---|
| D1 | 移植上游源码，重写样式层 | 依赖上游 crate 只换主题 | 上游把大写、2px 边框、斜线等写进组件结构，主题换不掉 |
| D2 | 一个库 crate `crates/ely-shadcn` | 基础、外观、门面三层 | 只有一个使用者，分层没有隐藏复杂度 |
| D3 | 网站用 Vite + TypeScript + three.js + Lenis，无前端框架 | React Three Fiber | 页面只有一个画布，框架不减少代码 |
| D4 | 光线追踪器用 Rust 写，编成 WASM SIMD，跑在 Worker | GPU 追踪 | 物理公式可以用 `cargo test` 验证，不依赖浮点渲染目标 |
| D5 | 真实组件用同源 iframe 承载，经 HTML-in-Canvas 画成 WebGL 纹理 | 只用截图 | 2026-12-23 在 Chrome 159 实测：实时重绘、3D 中可点击、640×480@2x 每帧 0.2 ms |
| D6 | 浏览器没有 HTML-in-Canvas 时，同一个 iframe 用 CSS `matrix3d` 叠在画布上 | 不支持 | 同一矩阵两种落点，功能一致，只少折射 |

## §6 验收

| # | 标准 | 判定方法 |
|---|---|---|
| 1 | manifest 为 360 条，编号与名称对上游 0001–0360 的差集为空 | `tools/ci.py` |
| 2 | 组件源码里硬编码的颜色、尺寸、时长为零；上游工业风残留（全大写、斜线、点阵字体、虚线禁用态）为零 | `tools/ci.py` |
| 3 | 24 套主题 × light/dark，正文对比度 ≥ 4.5:1，焦点环与图表 ≥ 3:1；切换主题不重建组件树 | `tools/tokens.py --check`、`tools/test_tools.py`、headless 测试 |
| 4 | 320 个主组件都有 demo 和 headless UI 测试，全部通过 | `tools/ci.py`、`cargo test` |
| 5 | 交互组件都有 role、label、键盘操作，触屏目标 ≥ 44pt | headless 测试：`tests/ui/main.rs` 的 `start` 按 `harness.rs` 的规则检查每个可按视图 |
| 6 | 画廊能逐页打开 360 个组件，无控制台错误；每页有示例代码和 props | Playwright |
| 7 | 落地页的 smooth scroll、three.js、WASM 都在工作；3D 场景里的真实组件能点击 | Playwright |
| 8 | 本机 Chrome 1440×900 全程滚动，帧间隔 p95 ≤ 16.7 ms | Playwright 采样 |
| 9 | Chromium、Firefox、WebKit 无页面错误；1440×900、1024×768、390×844 的 light/dark 无遮挡；减少动态效果与无 WebGL 时内容完整 | Playwright 与截图 |
| 10 | https://elynsh-shadcn.elydora.com 与 `/gallery/` 返回 200，线上端到端测试通过 | Playwright 跑线上地址 |
| 11 | 公开仓库 `ELY-Open-Source/ELY-NSH-Shadcn-Components`，CI 通过，README 有中英文 | GitHub |
| 12 | 单文件 ≤ 1000 行；注释 ≤ 1 行；无弃用代码 | `tools/ci.py` |
| 13 | 全项目审计：每条发现有位置、结论和处理；文档与代码一致 | `docs/audit.md`，reviewer 复核 |
| 14 | 提速：每个慢点有改前改后实测，目标 100 倍；达不到的写实测倍数和瓶颈 | `docs/audit.md` 的测量表 |
| 15 | 精简：没有死代码、无用文件、过期文档和重复样板，功能、测试覆盖不减；不设行数指标 | `docs/audit.md` 的删减项全部处理，验收 1–6 仍通过 |
| 16 | 修过的缺陷都有性质测试 | 缺陷清单逐条对应测试名，`cargo test` |
| 17 | 隐含不变量逐条列出，每条有证明、穷举或反例；反例已修 | `docs/invariants.md`，Kani 与 `cargo test` |
