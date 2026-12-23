# TASKS

自上而下做，不跳项。每条：取文案（如有）→ 实现 → reviewer 通过 → 勾选 → commit + push。
状态：`[ ]` 未做，`[x]` 完成，`[!]` 未完成（写明原因）。验收编号见 `PRD.md` §6。

## 假设

- A1 「父目录的 ELY NSH 组件库」指同级目录 `ELY-NSH-Components`，提交 868f3cc7，v0.3.4。只读，不改。
- A2 NSH 钉死 0.10.1，与上游和本机 CLI 一致。
- A3 只建 GitHub 仓库和部署网站，不发布 crates.io：用户未要求。
- A4 平台验证只跑本机能跑的 web 与 windows。其余平台由 NSH 提供，未实测的在 README 写明。
- A5 主题取 shadcn v4 注册表现有的全部 24 套（2026-12-23 读取 `apps/v4/registry/themes.ts`；经典 12 套里的 slate、gray 已不在其中）。24 × 15° = 360°，滤光轮直接使用。
- A6 `muted-foreground`、`ring` 在 shadcn 原值下不满足 4.5:1 与 3:1，保色相只调明度（中性主题 #737373→#707070；焦点环以 50% 强度绘制，按混合后的颜色算 3:1，浅色 #2a2a2a、深色 #b0b0b0）。`primary` 与输入框边框保持 shadcn 原值，不要求 3:1。图表五色全主题共用，经 dataviz 校验器验证明暗两组。
- A7 不用 Vercel 的标志。品牌用 ELY 自己的标记。
- A8 HTML-in-Canvas 按 Chrome 155 起的接口写（`content="drawable"`、`texElementSubImage2D`、`updateElementGeometry`），运行时检测，不申请 origin trial。
- A9 项目没有登录与权限，`/auth-implementation-patterns` 不适用。
- A10 子 Agent 总数 ≤ 15，在项目内的 git worktree 里改各自的组件文件，由 main 合并。
- A11 `/hai-razor` 的 HTML 报告按技能写到 `/tmp`，在项目目录之外，不生成；结论写在 `PRD.md` §4。
- A12 advisor 拆分评审（2026-12-23）采纳：风险探针与部署提前到 T02；残留检查写在换皮之前；共享变体在分批之前改名；demo 文案随批次取；T10 单独过审后再并行；删落地页搜索与 `docs/site.md`。未采纳：社交卡片保留，分享链接需要它。
- A13 T02 探针结果（2026-12-23，本机 Chrome 159、Playwright 的 Firefox 与 WebKit）：1 个与 3 个实时 iframe（640×480@2x）滚动 5 秒，Chrome 帧间隔 p95 均为 16.8 ms，60 Hz 垂直同步上限；折线图、面积图、十万行表格都能进 WebGL 纹理，条件是给 iframe 内的 canvas 单独合成层；3D 中点击按钮成功。CSS `matrix3d` 叠放在 Chrome、Firefox 点击成功。Playwright 的 Windows WebKit 不做透视与 w 除法，叠放矩阵须先除以 m44，透视效果在该构建上无法验证。
- A14 NSH 的 `describe` 构建固定非增量，改一个组件要重编整个 crate（本机约 90 秒）。并行换皮时，各 worktree 用 `.tmp` 里的脚本只编译自己那组组件与依赖，裁剪不提交。

- A15 画廊 Props 表的说明取自 Rust 文档注释，属于代码注释，不经 writer；示例代码由 demo 源码生成，文案就位，去掉画廊自己的导入。
- A16 测试框架检查每个可按视图的触控目标。尚未换皮而不达标的模块列在 `tests/ui/main.rs` 的 `UNSIZED`，随批次移出，T21 清空并删掉名单。

## §0 准备

- [x] T00 仓库：git、`.gitignore`、LICENSE、`PRD.md`、`agents.md`、本文件；GitHub 公开仓库；首次 push。

## §1 组件库地基

- [x] T01 移植：上游基础组件、行为层、headless 测试、demo 进 `crates/ely-shadcn` 与 `gallery/`，导入名改为 `"ely/shadcn"`；清单裁到 360 条；`tools/` 去掉相似度、组合、Omarchy、帧测、快照；编译与测试通过；GitHub Actions 从这里开始跑。
- [x] T02 探针与首次部署：画廊部署到正式域名（域名、25 MiB 上限）；三个探针：1 个与 3 个真实 iframe 下的滚动 p95，图表与滚动列表的纹理捕获，三引擎的 `matrix3d` 叠放与点击。
- [x] T03 Token：`style/tokens.json`（色彩、字号、间距、圆角、描边、阴影、动效）、生成器、Geist 字体、24 套主题、对比度校验；同一次提交迁移全部调用处。
- [x] T04 样式原语与检查：排版、表面、焦点环、禁用态、浮层进出场、弹簧、Lucide 图标；`tools/ci.py` 加残留、文件长度、注释检查。
- [x] T05 标杆组件：Button、IconButton、Badge、Card、TextField、Select、Checkbox、Switch、Tabs、Dialog、Tooltip、Kbd；共享变体改名；`docs/conventions.md`；截图工具（Playwright）。
- [!] T06 说明文案：360 个组件各一句说明（writer）。第 3 轮审查仍拒 0194、0308 两条，已按审查依据改正，未复审；随 T17、T20 复审。
- [x] T07 画廊：外壳、搜索、主题、预览/代码/API 三个页签（数据由 demo 源码与 Rust props 生成）、供落地页嵌入的 stage 模式。

## §2 组件换皮

每条：demo 文案（writer）、外观、变体、测试、light/dark 与手机宽度截图。T10 先单独过审，再并行 T11–T20。

- [!] T10 按钮、开关与勾选、数值输入、导航原子（0001–0012、0041–0058、0111–0120）。第 3 轮审查仍拒 2 条（0058 的加号步进与数值吸附），已按审查依据改正并补测试，未复审；随 T21 复审。
- [ ] T11 文本输入、选择、日期时间（0013–0040、0199–0210）
- [ ] T12 显示与排版、反馈与状态（0059–0086）
- [ ] T13 媒体与图像、布局、文件与上传（0087–0110、0245–0254）
- [ ] T14 表单、移动端（0121–0140、0293–0300）
- [ ] T15 数据展示、桌面与窗口（0141–0162、0283–0292）
- [ ] T16 导航、通信与协作（0163–0180、0269–0282）
- [ ] T17 浮层与对话、媒体播放（0181–0198、0231–0244）。Carousel 与 ImageGallery 把量到的宽度又设给子项，放进由内容撑开宽度的容器时宽度翻倍到无穷、应用崩溃：去掉这个反馈，附回归测试。
- [ ] T18 图表、波形与信号、面板结构（0211–0230、0343–0360）
- [ ] T19 编辑器、音序与节奏（0255–0268、0331–0342）
- [ ] T20 物理控件、显示器与仪表（0301–0330）
- [ ] T21 全库检查：`tools/ci.py` 第 1–5、12 项通过；360 页逐页打开无错误。

## §3 网站

- [ ] T30 骨架：Vite、TypeScript、主题变量、Lenis、导航。
- [ ] T31 `crates/spectra`：二维光谱光线追踪，Snell、Fresnel、色散、CIE 配色、光程；单元测试；Worker。
- [ ] T32 真实组件表面：iframe → WebGL 纹理与命中，CSS `matrix3d` 降级。
- [ ] T33 首屏：光束飞行、玻璃色散、真实组件受光、跟随指针的透镜。
- [ ] T34 光谱仪：360 块刻有组件的玻璃片，按波长排列，可滚动、拖动、键盘操作，当前片换成真实组件。
- [ ] T35 解剖：真实组件按像素、布局、语义、触控分层展开。
- [ ] T36 滤光轮：24 套主题，整页与真实组件同步切换。
- [ ] T37 组装：由组件库拼成的完整仪表盘，飞入、归位、可操作。
- [ ] T38 合光：光谱合成白光，打开画廊；页脚；社交卡片。
- [ ] T39 质量：落地页与 `/gallery/` 的帧率、手机、减少动态效果、无 WebGL、无障碍、三引擎、三视口、light/dark。

## §4 交付

- [ ] T40 端到端测试并入 GitHub Actions；含画廊文档加载失败后重试、启动期间到达的 `stage.set` 不被覆盖（两者 `nsh test` 测不到）。
- [ ] T41 正式部署，线上端到端测试通过。
- [ ] T42 README 中英文；核对 `agents.md`。
- [ ] T43 终审：advisor 终审，按 PRD §6 输出核对表，单列 `[!]`。
