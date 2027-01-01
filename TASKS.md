# TASKS

自上而下做，不跳项。每条：取文案（如有）→ 实现 → reviewer 通过 → 勾选 → commit + push。
状态：`[ ]` 未做，`[x]` 完成，`[!]` 未完成（写明原因）。验收编号见 `PRD.md` §6。

## 假设

- A1 「父目录的 ELY NSH 组件库」指同级目录 `ELY-NSH-Components`，提交 868f3cc7，v0.3.4。只读，不改。
- A2 NSH 钉死，跟随上游稳定版；2026-12-29 由 0.10.1 升到 0.11.1（T60），2026-12-31 升到 0.12.0（T66）。
- A3 2026-12-31 用户定：本库也发 crates.io，包名 `ely-nsh-shadcn`，从 0.3.0 起随每个版本标签一起发（T69），取代原先“不发布 crates.io”。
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

- A17 用户反馈（2026-12-23）：线上仍是旧的工业风。原因有二：正式域名停在 T02 的移植版；组件外观此前没有对照 shadcn 源码。自此以 `shadcn-ui/ui` 主干的 `apps/v4/registry/new-york-v4/ui`（官网当前启用的 New York 风格，圆角基准 0.625rem）为准，用官网 `/view/new-york-v4/<示例>` 实测对数；每合并一批就部署一次。
- A18 T11、T13、T14、T16–T20 的并行 Agent 随用户打断停止，不重启，余下由 main 完成。
- A19 NSH 0.10.1 的提示框没有箭头接口，Tooltip 不画箭头，与 shadcn 有这一处差别。
- A20 本轮（2026-12-23）从 `next` 分支续跑：T11–T20 的在制品与网站分支都已并入 `next`，未审查，另有 0331–0342 一批未提交。取代 A18：用户要求并行，本轮子 Agent 总数 ≤ 15。
- A21 名为 advisor、reviewer、writer 的 pane 属于 `refect` 项目的会话，不占用；本项目用 `shadcn-advisor`、`shadcn-reviewer`、`shadcn-writer`。
- A22 用户给的三台机器：7888 就是本机；Mac 与 Omarchy 已有 huacnlee/cargo 0.103.0-4，`stable` 已是 1.100.1，target 齐全。两台的默认工具链是别的项目钉住的版本，未改。Omarchy 磁盘只剩 6 GB，不在上面做完整构建。
- A23 基线（`next`，2026-12-23）：`tools/ci.py` 37.5 秒，其中 `check_access` 35.9 秒；headless 测试编译 58 秒、运行 12 秒，27 条失败；残留检查 110 处；硬编码 3 处、无障碍 4 处；线上首页传输 5.2 MB、首次绘制 0.6–0.9 秒，画廊 4.2 MB、1.0–1.4 秒；仓库 61,288 行（`main`，扫描含 Rust、Python、TS）。
- A25 advisor 拆分评审（2026-12-23，第二次）全部采纳。行数口径：`git ls-files` 里的 rs、py、ts、tsx、mjs、js、css、html、json、md、yml，不含锁文件与 `gallery/reference.json`；T23 后重量。
- A24 精简的边界（用户 2026-12-24 定：不要求减半，只求精简、简约）：`styled/` 六行窗口的重复率为 437/49,654，重复代码很少。减行靠删生成物入库、死代码、合并样板，不靠压缩排版，不删功能与测试覆盖。
- A26 两个 main 会话并行（2026-12-23 11:05 起）：10:04 开始的会话在 `main` 与 `next` 上做组件、审计和仪表盘；另一个会话在 `spectra` 分支做 T31 与 T54 的追踪器部分，只改 `crates/spectra`、`docs/invariants.md`、`site/src/light`、`tools/light.mjs` 和 CI 的证明步骤。
- A27 审计查到的追踪器缺陷，交 `spectra` 分支处理：`trace.rs:208` 片尾 360 条光束里 110 条起点超出 i16 被截断，最大偏 5.22°；`scene.rs:205-216` 圆角重复命中，随机测试 0.26%；`trace.rs:175` 脉冲用相折射率，应为群折射率；`Tracer::around`、`Scene::glass` 传 4 会 panic；`light/worker.ts:35` WASM 加载失败没有降级；`worker.ts:42-50` 画面静止时仍满速追踪，占 1.73 核；`light/table.ts:160` 不处理上下文丢失，`:161` 在首次绘制前同步建 WebGL。
- A28 A27 各条已在 `spectra`、`light` 分支处理并合入，依据与实测见 `docs/invariants.md`。做追踪器的会话连不上三个 Worker：`ely ask` 与 `ely tasks` 都报 No Ely session found。改由一个未参与编写的子 Agent 审查，问题已改；T31、T54 的追踪器部分与 T40 仍需 reviewer 过审后再勾选，请由能联系 reviewer 的会话提交。
- A29 交给做组件的会话：`search_field.rs`、`find_replace.rs`、`spotlight.rs` 把 `AccessibilityRole::Search` 放在外框上，网页上读成一个没有名字的搜索框，里面另有一个文本框（axe 与 Chrome 无障碍树实测）。演示里的工业风素材（`panel.png`、`scope.mp4`、`take1–4.png`）已删，换成网站、终端与发票；T13 分支里相关的导入行没有改过，合并时保留 `main` 的。

## §0 准备

- [x] T00 仓库：git、`.gitignore`、LICENSE、`PRD.md`、`agents.md`、本文件；GitHub 公开仓库；首次 push。

## §1 组件库地基

- [x] T01 移植：上游基础组件、行为层、headless 测试、demo 进 `crates/ely-shadcn` 与 `gallery/`，导入名改为 `"ely/shadcn"`；清单裁到 360 条；`tools/` 去掉相似度、组合、Omarchy、帧测、快照；编译与测试通过；GitHub Actions 从这里开始跑。
- [x] T02 探针与首次部署：画廊部署到正式域名（域名、25 MiB 上限）；三个探针：1 个与 3 个真实 iframe 下的滚动 p95，图表与滚动列表的纹理捕获，三引擎的 `matrix3d` 叠放与点击。
- [x] T03 Token：`style/tokens.json`（色彩、字号、间距、圆角、描边、阴影、动效）、生成器、Geist 字体、24 套主题、对比度校验；同一次提交迁移全部调用处。
- [x] T04 样式原语与检查：排版、表面、焦点环、禁用态、浮层进出场、弹簧、Lucide 图标；`tools/ci.py` 加残留、文件长度、注释检查。
- [x] T05 标杆组件：Button、IconButton、Badge、Card、TextField、Select、Checkbox、Switch、Tabs、Dialog、Tooltip、Kbd；共享变体改名；`docs/conventions.md`；截图工具（Playwright）。
- [x] T06 说明文案：360 个组件各一句说明（writer）。第 3 轮审查仍拒 0194、0308 两条，已按审查依据改正；0194 随 T17 复审，未再报错；0308 随 T20 复审通过。
- [x] T07 画廊：外壳、搜索、主题、预览/代码/API 三个页签（数据由 demo 源码与 Rust props 生成）、供落地页嵌入的 stage 模式。

## §2 组件换皮

每条：demo 文案（writer）、外观、变体、测试、light/dark 与手机宽度截图。T10 先单独过审，再并行 T11–T20。

- [!] T10 按钮、开关与勾选、数值输入、导航原子（0001–0012、0041–0058、0111–0120）。随 T21 复审三轮仍未过，余下见 T21 第 1、2 条。
以下 T11–T20 已在 `next` 有在制品。reviewer 逐条过审，条目之间串行，条目之内并行。

- [x] T23 并轨：`next` 与未提交的 0331–0342 并入 `main`；`check_access` 改成每文件分词一次，输出与旧版逐行相同；部署一次。
- [!] T24 27 条失败测试按根因修复，`reference.json` 更新，CI 通过。三轮未过；原四条已修，随 T21 复审余下见 T21 第 4–9 条。
- [ ] T50a 审计：代码、工具、文档、配置逐块只读，发现写入 `docs/audit.md`。
- [ ] T52a 机械删除：死代码、无用文件、过期文档；重量基线。
- [!] T18 图表、波形与信号、面板结构（0211–0230、0343–0360）。三轮未过；原五条已修，随 T21 复审余下见 T21 第 3 条。
- [x] T19 编辑器、音序与节奏（0255–0268、0331–0342）。第 3 轮的遗留随 T21 修复，复审通过。
- [!] T20 物理控件、显示器与仪表（0301–0330）。三轮未过；原六条已修，随 T21 复审余下见 T21 第 1、2 条。
- [x] T11 文本输入、选择、日期时间（0013–0040、0199–0210）。第 3 轮的遗留随 T21 修复，复审通过。
- [x] T12 显示与排版、反馈与状态（0059–0086）。第 3 轮的遗留随 T21 修复，复审通过。
- [x] T13 媒体与图像、布局、文件与上传（0087–0110、0245–0254）
- [x] T14 表单、移动端（0121–0140、0293–0300）
- [x] T15 数据展示、桌面与窗口（0141–0162、0283–0292）。第 3 轮的遗留随 T21 修复，复审通过。
- [x] T16 导航、通信与协作（0163–0180、0269–0282）。第 3 轮的遗留随 T21 修复，复审通过。
- [x] T17 浮层与对话、媒体播放（0181–0198、0231–0244）。含 Carousel 与 ImageGallery 的宽度反馈崩溃，附回归测试。第 3 轮的遗留随 T21 修复，复审通过。
- [!] T22 对照官方源码的汇总表：核对本身是 T11–T20 每批的过审标准（高度、内边距、圆角、边框、字号、阴影、悬停、深色取值，差值为 0 或写明原因）。三轮未过，结果在 `docs/shadcn.md`。第 3 轮未修（官方文件指 `c257f68`）：
  1. `avatar_group`：放得下时 `room` 为 `None`；外框宽度不变而人数增加（144pt，100 人变 104 人）时不再测量，仍显示四个头像。
  2. `avatar_group`：计数模板只有空格时画图标，测宽仍按文字，头像全部隐藏。
  3. 对照表 MegaMenu 行与“屏宽”一条：紧凑窗口（NSH 以 600pt 为界）内边距为 8、4；“不读屏宽断点”不成立。
  4. 对照表 Select 行：未选项左右内边距各 8，官方右侧 32；下拉箭头没有 `opacity-50`。
  5. 对照表 Tabs 行：未选中字色的差异只在浅色下成立，深色两边都是 `muted-foreground`。
  6. 对照表 Popover 行：官方 `gap-1` 只在 Header 内生效，不是标题与正文的间距。
  7. 对照表 CommandPalette 行：命令行没有图标；官方搜索图标 16，`h-5` 是行内图标。
  8. 对照表 Avatar 行：触屏的 PresenceAvatars 不重叠，相邻头像间隔 12。
  9. 对照表 Alert 行：默认图标用 `info`，官方继承 `card-foreground`。
  10. 对照表 Chart 行：图例字号 14、色块间距 8、没有纵向内边距，官方 `text-xs`、`gap-1.5`、`pt-3` 或 `pb-3`。
  11. 对照表 MessageBubble 行：默认气泡用 `secondary`、没有边框，官方用 `primary` 加 1 的透明边框。
- [!] T21 全库检查：`tools/ci.py` 第 1–5、12 项通过，`UNSIZED` 与 `RESTYLING` 删除；360 页逐页打开无错误；复审 T10、T24、T18、T12、T11、T15、T16、T17、T19、T20 的 `[!]`。三轮未过，T10、T18、T20、T24 随之未过。各批留下的待修：
  - 已改：T10、T24 与各批 `[!]` 下列出的全部条目；文案一律去空白后判断；骨架查相邻热区重叠、滚动容器裁剪、没有属性的可按视图。余下边界：`loop_brace` 轨道窄于 163pt 时部分循环体不足 44pt；`masked_input` 295 种单字符删除里 13 种分不清删的是哪个。
  - 已改：`gantt_chart` 只画视口附近的天（调试构建，10 年 446→35 毫秒）；`diff_viewer` 按位并行比较（5000 行约 1 秒→23 毫秒）。未解决：5000 行差异打开仍约 3.5 秒，每行都画。
  - 已改：T20 六条；`piano_roll` 用 Shift 加方向键移动音符；A29 的 `Search` 角色只放在输入框上；骨架的 `area` 按内容与视口裁剪滚动容器，由此查出并修了 `clip_launcher` 的停止按钮（41pt）。
  - 选中项消失时只改显示、不上报，`picker_wheel` 例外；口径已写进 `docs/conventions.md`。
  - 已改：`json_viewer`、`code_editor` 的“已复制”随值换掉而消失；`data_table` 与 `pivot_table` 的排序跟着标题走。
  - `nsh test` 的警告：“在 effect 里写信号”来自用 `effect` 把 prop 抄进信号，全库约 79 处，随 T52 换成 `linked_signal`；“在组件体里写信号”只在画廊的 `App.test.tsx` 出现，未定位。
  - 待查：用普通数字测宽、用等宽数字显示。同时用到 `measure` 与 `tabular_nums` 的文件有 31 个，先看量的就是那串数字的 `pivot_table`、`kpi_strip`、`countdown`、`playback_speed`。
  - 第 3 轮九条未修（路径相对 `crates/ely-shadcn/`）：
    1. `behavior/dial.rs`：范围 `-3e23..0`、步长 `5e22`，按 End 得 `-33554432`；归零条件要求 `max > 0`。
    2. `behavior/dial.rs`、`scrubbable_number`：连续范围 `0..2e307`、初值 0，PageUp 先乘 10 溢出，直接到上限，应为 `2e306`。
    3. `grid_label_strip`、`look::nearest`：仅第 1、4 组有名称，app 指向第 3 组时显示第 1 组，没有选更近的第 4 组。
    4. `tests/ui/harness.rs`：不可聚焦的 Option、TreeItem、Cell 只因别处得焦而换背景色，就被判为键盘可达。
    5. `tests/ui/harness.rs`：原本已选中的不可聚焦按钮，只更新标签也被判为可达；没有检查选中状态是否变化。
    6. `tests/ui/harness.rs`：按键后新增同角色、同名的控件并聚焦，会被当成原控件，原控件漏报。
    7. `tests/ui/harness.rs`：手机布局切到 MacOS 时若重建选项，名单是旧节点 ID，已得焦的新选项仍报不可达。
    8. `tests/ui/main.rs`：原实例有非焦点控件时，首屏的缺角色、缺名称结果被副本覆盖。
    9. `tests/ui/main.rs`：手动时钟早于 Unix 纪元且需走查时，负秒数让 `Duration::from_secs_f64` panic。
  - 注释错误未改：`tests/ui/grid_label_strip.rs:77` 写前两组无名，实际只有第二组。

## §3 网站

在制品已在 `next` 并已上线：T30–T36、T38。逐条过审后勾选。

收尾口径（2026-12-24，用户说“差不多就行”）：余下条目合并审查一次，只修影响使用的问题，其余记在本清单。先修 T21 第 1–3 条与 T22 第 1、2 条；T21 骨架的 6 条、T22 对照表的 9 条、T51、T53、T54 的余量不再追，保留已做的部分。用户同日指示跳过：精简（T52a、T52）与手机实机验证（T39 的一部分），PRD §6 对应项在验收表写“按用户要求跳过”，不写通过。T21 第 3 条不改：`look::nearest` 退到前一项是共用规则。T21 第 1、2 条与 T22 第 1、2 条已修并有测试。用户随后指示直接提交：合并审查、README 更新与终审不做，未勾选与 `[!]` 的条目保持原状，不算通过。

- [ ] T30 骨架：Vite、TypeScript、主题变量、Lenis、导航。两轮打回的 9 条已改，浏览器测试 88 条通过；第 3 轮并入网站的合并审查。
- [ ] T31 `crates/spectra`：二维光谱光线追踪，Snell、Fresnel、色散、CIE 配色、光程；单元测试；Worker。实现完成，待 reviewer（A28）。
- [ ] T32 真实组件表面：iframe → WebGL 纹理与命中，CSS `matrix3d` 降级。
- [ ] T33 首屏：光束飞行、玻璃色散、真实组件受光、跟随指针的透镜。
- [ ] T34 光谱仪：360 块刻有组件的玻璃片，按波长排列，可滚动、拖动、键盘操作，当前片换成真实组件。
- [ ] T35 解剖：真实组件按像素、布局、语义、触控分层展开。
- [ ] T36 滤光轮：24 套主题，整页与真实组件同步切换。转动中按住会离手的问题已改：按下与拖动时用 `Spring.hold` 清掉残留速度；没有专门测试。
- [ ] T37 组装：由组件库拼成的完整仪表盘，飞入、归位、可操作。文案已有 `dashboard_title`、`dashboard_body`。已并入 `main`，浏览器测试覆盖归位与操作；待合并审查。
- [ ] T38 合光：光谱合成白光，打开画廊；页脚；社交卡片。
- [ ] T39 质量：落地页与 `/gallery/` 的帧率、手机、减少动态效果、无 WebGL、无障碍、三引擎、三视口、light/dark。WebKit 的透视在 Mac 上验证。已做：三引擎、三视口、明暗、减少动态效果、没有光的版本、axe 都在 `site/e2e`；本机 1440×900 全程滚动 p95 16.8 ms、中位数 16.7 ms，超过 25 ms 的 4 帧（2026-12-23）。未做：手机实机、Mac 上的 WebKit 透视、画廊帧率。

## §3b 全项目治理（PRD §1 追加，验收 13–17）

- [ ] T50 审计的发现全部处理；README、`agents.md`、`docs/` 与代码再核一遍。
- [ ] T51 提速：`ci.py`、测试、构建、画廊与首页加载，逐项量、改、再量。页面加载随 T39。
- [ ] T52 精简：合并测试与 demo 的重复样板，不设行数指标；每删一批跑全部检查，不删覆盖。
- [ ] T53 性质测试：从 git 历史、审查记录与回归测试整理缺陷清单，每条写成性质测试。
- [ ] T54 不变量：列出隐含不变量；`spectra` 的不 panic、不越界、波长映射、`sqrt` 参数非负用 Kani 证明（CI 上跑），有限域穷举，其余用性质测试找反例；反例当缺陷修。追踪器部分完成，待 reviewer（A28）；组件库部分未做。

## §4 交付

- [ ] T40 端到端测试并入 GitHub Actions；含画廊文档加载失败后重试、启动期间到达的 `stage.set` 不被覆盖（两者 `nsh test` 测不到）。`site/e2e` 已有画廊、光线、落地页三组，CI 任务 `browser` 已加，待 reviewer（A28）。T37 合入后补仪表盘。
- [ ] T41 正式部署，线上端到端测试通过。
- [ ] T42 README 中英文；核对 `agents.md`。
- [ ] T43 终审：advisor 终审，按 PRD §6 输出核对表，单列 `[!]`。

## 持续维护（用户 2026-12-29）

五个 ELY 仓库的维护归到一个 Cindy 会话。每天 02:30（纽约）扫描。普通修复或上游 patch 升级，本库 patch 加一；上游 minor 跨档，本库 minor 加一、patch 归零。
- 扫描 2026-12-29 02:30：无议题、PR。crates.io 的 nsh 系列 0.11.1，本库 0.10.1，落后一个 minor。main 的 CI 51670937117（ddb150bc）红：`browser` 的“a component on the ring is alive”超过 120 秒，其余 91 条过。
- [x] T60 跟随 NSH 0.11.1：四个 nsh crate、CI 的 CLI、文档里的版本同升，行为变化随改。
  - 完成标准：锁文件里 nsh 系列只有 0.11.1；`cargo test --workspace`、`nsh check .`、`node tools/reference.mjs --check`、CI 四个任务通过；reviewer 审。
  - 不改 API 就能编。0.11 的无头测试按扩大的触控区判定点击（真机早已如此），`only_a_link_out_of_the_app_has_an_arrow_and_opens_its_address` 因此失败：下一行不能按的链接，触控区盖住上一行链接的中点。原测试不改。
  - 审查第 1 轮打回：Checkbox、Switch、小号 ToggleChip 禁用时同样盖住上一行。按同一根因统一改：`adaptive::live_slop`，不能按的控件不占扩大的触控区。新测试 `a_control_that_takes_no_press_leaves_the_link_above_it_alone` 三种组合，改前皆败，改后皆过。两个都能按的控件紧挨着上下排仍会相互盖住，靠使用者留间距。
  - 审查第 2 轮打回：共用构造函数 `entry`（各输入框）与 `round_button`（Lightbox 的翻页键）先外扩，禁用由调用处另设，漏改。问过 advisor：NSH 的命中判定不看禁用，只能由本库在设外扩处保证。改为两者都收 `disabled`，在一处同时设禁用与外扩，调用处不再单独禁用。Overlay 打开时，被盖住的内容靠祖先禁用，外扩仍在，同样盖住邻居；照 FieldSet 给它设 `pointer_events`。
  - 新测试 `disabled_touch`：把一批能禁用又扩大触控区的控件禁用后挂载（没挂到的见 T63），凡标为禁用的视图外扩须为零；去掉修复即查出 32 处。Overlay 另有一条，改前败。`entry` 的 `invalid` 与 `disabled` 传反也有一条查出。
  - 2026-12-29，`ely-linux`（Debian 12 x86_64，huacnlee/cargo 0.103.0-5）：工具测试 18 过，`tools/ci.py` 全 PASS；单测 70 过；界面测试 1237 过、1 败（即上一条）、4 忽略（原有），改后 link 相关 10 条全过，整套由 CI 再跑。本机 `nsh check .`（CLI 0.11.1）与参考文件核对通过。
  - 审查第 3 轮 PASS（2c3eabc）。PR #1 于 2026-12-29 变基合并为 9f3f537，内容与审过的一致。PR 的 CI 四项全绿；`ely-linux` 整套：单测 70、界面测试 1242、另 36 过，0 败，4 忽略（原有）。未在 Mac 和真机上跑。
- [x] T63 `disabled_touch` 没挂到的分支（T60 第 3 轮可推迟项）：NumberField 的 Unit 键、密码框的显示键、Tag 的移除键、TransferList 的四键与搜索框、小号 PowerToggle（默认 48 点不外扩，32 点才外扩）。补齐挂载条件，或把测试名与记录限定为所挂载的视图。
  - 2026-12-29：挂上了 Unit 键（单位变体）、密码框的显示键、Tag 的移除键（要有名称与监听）、TransferList 的四键与搜索框、小号 PowerToggle，并逐个核名称确已挂上。五处修复一起去掉时，测试点出其中八个键（搜索框走共用的 `entry`，原先就查得到），已还原。本机 `disabled_touch` 两条过，`tools/ci.py` 全 PASS。审查第 1 轮 PASS（f7823f28）；整套界面测试由推送后的 CI 跑。
- [x] T61 `browser` 任务不稳：“a component on the ring is alive”在托管机上超时。先看 T60 的 CI 结果；查明慢在哪一步，修根因，不放宽时限。
  - 近三次红各败一条（2026-12-29 查）：51662979371 是 WebKit 的主题链接，ddb150bc 已修；51670937117 是开关那条；52520469968 是“the wheel moves the page smoothly”。托管机没有显卡，圆环与各层都由 CPU 画。
  - 开关那条：`ely-linux` 限 4 核，1280x800 时圆环每帧约 1.7 秒，一条测试 111 秒，贴着 120 秒的上限；慢在每帧要画的像素。窗口改为 640x480，每帧约 0.42 秒，同样的步骤 28 秒。限时没有放宽。
  - 滚轮那条：靠真实帧数看途经的位置，一帧卡 0.66 秒就从 290 到 596。改为由测试推进页面的时钟，每帧 16 毫秒，与机器快慢无关；仍要求从转动滚轮起 2.5 秒内到位。4 核 5 次、单核 2 次皆过；`lerp` 改成 1（不平滑）或 0.03（太慢，差 7 点）都败。
  - 审查第 1 轮打回一处：初版到 3.1 秒才核终点，比原来松，`lerp` 0.03 会漏过。已改回 2.5 秒；暂停时钟的余量由 1 秒加到 60 秒。
  - 试过又撤的：给 Lenis 的步长设 64 毫秒上限。每帧 1.5 秒的机器上，同一次滚动要约 17 秒才到，原来 5 秒左右即到（探针在 6.4 秒读到 600，含固定等待），页面原来的做法是对的。
  - 其余画圆环或仪表盘的测试没有改，窗口仍是原来的大小；整套由 CI 跑。
  - 审查第 2 轮 PASS（2026-12-29）。f85c11f 在 main 上的 CI 52623120754 四项全绿，`browser` 15 分钟。
- [!] T62 发布 0.2.0：首个正式版。工作区版本、标签、GitHub Release、官网；不上传 crates.io。依赖 T60，main 的 CI 全绿。另做约 60 秒更新视频，放 `promo/0.2.0/`。
  - 审查前两轮打回发布说明与 README：360 个组件并非都从 `ely/shadcn` 导入，测试有 4 条跳过，示例漏了必填的 `label`。根因：接入方法没有在使用方的应用里试过。
  - 2026-12-29 本机（Windows x64，NSH CLI 0.11.1，Rust 1.100.1）用空应用试接：`nsh add` 失败，仓库根没有包；子模块加 `nsh.json` 的 `rust`、`theme` 走通，`nsh check` 过，测试里 Button 与 LinkButton 都显示；`tsconfig.json` 须排除 `vendor`，否则网站代码过不了类型检查。文案按此重写，标签推送后照文案再接一次。
  - 审查第 3 轮（2026-12-29）仍未过，照三轮规则标 `[!]`，未发布。未解决：安装第一步没说应用目录须是 Git 仓库，全新目录照做即报 not a git repository；另一处可推迟，切到标签后没提示 `git add vendor/ely`，默认分支超前时父仓库会记成别的提交。版本改动与文案留在分支 `upkeep/release-0.2.0`，余项在 T64。
- [x] T64 接 T62：安装第一步补上 `git init` 的前提与 `git add vendor/ely`，三处同改（README、发布说明中英），再发 0.2.0。
  - 完成标准：在全新的空目录里照文案逐字做一遍，`nsh check` 与应用测试都过，父仓库记下的是所切的提交；过审；main 的 CI 全绿；标签、Release、官网都在，标签推送后照文案再接一次。更新视频另算，失败不重发软件。
  - 2026-12-29 本机试（Windows x64，NSH CLI 0.11.1，Rust 1.100.1，全新空目录，`nsh init` 后照文案做，标签未建，以提交 a0596fd 代）：不先 `git init` 即报 not a git repository；切换后不 `git add`，父仓库记的是默认分支的 20cda8a；照改后的步骤，`nsh check` 过，应用测试 1 过 0 败，父仓库记的是 a0596fd。
  - 审查第 1 轮 PASS。5e69175 在 main 上的 CI 四项全绿；签名标签 v0.2.0 指向它，Release 已公开，没有上传 crates.io；官网同一提交构建并部署，首页与画廊和构建逐字节一致。
  - 标签推送后照文案从 v0.2.0 又装一次：父仓库记的是 5e69175，`nsh check` 过，应用测试 1 过 0 败。
- [x] T65 0.2.0 的约 60 秒更新视频，放 `promo/0.2.0/`：先查姊妹库上一版的成片、脚本、分辨率、语言与渠道，用本版真实画面。
  - 2026-12-29 查过姊妹库：最近一支更新视频是 v0.2.1 的（60 秒，1920 x 1080，60 fps，HyperFrames，`video/UPDATE.md`），其后各版没有。分镜写在 `promo/0.2.0/BRIEF.md`，字幕交 writer。渲染在本机，不占 Mac。
  - 2026-12-30：字幕定稿，成片渲好（60 秒、3600 帧、1920 x 1080、60 fps、h264 与 aac、−14.0 LUFS、峰值 −2.0 dBFS），逐场看过。审查第 1 轮打回：组件墙是旧图、第 5 场字幕、配乐授权；重拍 320 张、改字幕、换 “Riptide”（CC BY 4.0）后第 2 轮 PASS。成片与 SRT 已附到 v0.2.0 的 Release，说明末尾加了配乐署名，散列与过审的一致（987041ec）。
  - 2026-12-30 用户指出那首是 ELY-NSH 的曲子，要求用 Suno 单独做。换成 “One Spectrum”（Suno，6aba5c9e，80 BPM），各场改切在小节线上，重拍重渲；审查第 1 轮 PASS（50224f2d，依据写在审查回报：Premier 付费档可用于公开宣传，不需署名）。Release 上的 MP4 与 SRT 已换（9b33c535），说明里的 “Riptide” 署名已删。
- [x] T66 适配 NSH 0.12.0（crates.io 2026-12-30T13:01Z；本库在 0.11.1）：全部 nsh crate、CLI 与配置。上游 minor 跨档，本库 minor 加一。先读上游变更，再定改动；与 ELY-NSH-Components 的 T76 一组。
  - 完成标准：锁文件里 nsh 系列只有 0.12.0；`cargo test --workspace`、`nsh check .`、`node tools/reference.mjs --check`、CI 四个任务通过；reviewer 审。
  - 改动：`editor().on_change` 改收 `EditorChange`（#8023），代码、查找替换、Markdown 三个编辑器随改，对外事件不变。拖动分隔条的角色由 `adjustable` 改为 `splitter`（#9013），测试工具 `harness.rs` 两种都认，仍要求带动作。
  - 本机（Windows，2026-12-31）：`cargo check` 0 错误 0 警告；测试 70、1242、36 过，0 败，4 忽略；`nsh check`（TypeScript 7.1.2）与 `reference.mjs --check` 通过。
  - 第 1 轮审查 PASS；PR #2 合并为 a8e906e，main 的 CI（52990964934）四个任务全过。
  - Apple 中日韩多行（#8946，读 0.12 的 `nsh-platform-macos/src/text.rs` 与 Mac 上的字体数据，没有截图核过）：现在行距恰为 `line_height`，不再加字体自带的行间隙。14 号字的字高，苹方 19.6、冬青黑体 14、Apple SD Gothic Neo 16.8，都不超过正文与输入框的 20，不改 token；苹方与 Neo 没有行间隙，间距不受影响，冬青黑体由 27 收到 20。
- [x] T67 发布 0.3.0：版本号、发布说明（writer）、标签、Release、官网；照 T64 的步骤，从标签再装一次。
  - 完成标准：升版提交的 CI 四项全过并过审；签名标签与 Release；官网与构建逐字节一致；从 v0.3.0 照文案装一次，`nsh check` 与应用测试过；crates.io 的包照 T69。只在 02:30 至 09:00（纽约时间）公开。
  - 2026-12-31：PR #3 第一次 CI 的 gallery 败在 “requests of an embedding page never undo a later one”（运行 53054922093）。测试同时发两条请求，测试驱动用两个线程抢同一把锁（`nsh-testing` 的 `on_app`），先后不定；败时最后停在先发的 0113。改为逐条等待并改名。驱动每条都等应用静下来才放锁，原来也不会重叠，所以“先一条的主题还没换完、后一条就到”这一情形一直没有被测到。
  - 2027-01-01：PR #3 合并为 def83e0，main 的 CI 53107363861 四项全过；签名标签 v0.3.0 指向它，Release 03:11（纽约）公开。官网从标签构建部署：645 个文件里 642 个逐字节一致，3 个 HTML（首页、画廊、404）只多出 Cloudflare 自动插入的统计脚本（367 字节，随请求头有无），其余字节相同；线上浏览器测试 92 过、12 跳过、0 败。子模块装法从 v0.3.0 在全新应用装一次（Windows）：父仓库记的是 def83e0，`nsh check` 过，应用测试 1 过；不带文件名的 `nsh test .` 连子模块的测试一起跑，1331 过、0 败、4 跳过。
- [ ] T69 crates.io 的包 `ely-nsh-shadcn`（用户 2026-12-31 定，并要求和 ELY NSH UI、ELY GPUI 的包区分清楚）。先于 T67 发布做完，随 v0.3.0 发。
  - 完成标准：`cargo publish --dry-run` 过；用打好的包在全新应用里 `nsh add`、`nsh check`、`nsh test` 过；包的说明、README、ELY-NSH-Components 的 README 都写明三个库的区别；过审；发布后从 crates.io 再装一次，同样三步过。
  - 名字：用现有的包名 `ely-nsh-shadcn`，与仓库、官网、产品名一致，crates.io 上没有人占用（2026-12-31 查）。ELY NSH UI 是 `ely-nsh-ui`、`ely-nsh-base` 与 20 个 `ely-nsh-<领域>`，GPUI 库是 `ely-gpui-component`；TSX 导入名也分开，`"ely/shadcn"` 对 `"ely/ui"`。
  - 改动：关键词加 `nshm`（NSH 扩展的惯用标记）等五个，类别 `gui`，测试不进包。包 823 KB：源码、24 套主题、字体与各自的许可。
  - 实测（Windows，2026-12-31）：dry run 过；全新应用从解开的包 `nsh add`、`nsh check`、`nsh test` 都过，不用子模块。同一应用里再加 `ely-nsh-ui`，两库能一起编译、导入名不冲突；但设了本库主题后画 ELY NSH UI 的按钮会崩溃（缺 `ely-disabled`，主题是整个应用共用的），所以写明一个应用只用其中一个。
  - 40 个别名在 `ely/aliases.tsx`，是 TSX，不在包里；要别名仍用子模块。
  - 第 1 轮（3dabde2）没过，两处已改：包里没有 MIT 许可正文，已放进 `crates/ely-shadcn/LICENSE`；安装说明没写必须先有主题，实测新应用不设主题就画 `variant="destructive"` 会崩溃，`Themes.set` 不等完成也崩。改为安装的必做一步，两种做法（`mount` 前 `await Themes.set`，或 `nsh.json` 的 `"theme"`）都在全新应用里测过。
  - 2027-01-01：0.3.0 已上架，注册表校验和与本地包一致（2391a421），372 项；从 crates.io 在全新应用 `nsh add`、`nsh check`、`nsh test` 都过。余下一项：ELY-NSH-Components 的 README 已写明区别（641610d4），在其 0.12.0 的 PR #5 分支上还没推，随它合并后勾。
- [x] T68 0.3.0 的约 60 秒更新视频，放 `promo/0.3.0/`：本版真实画面，配乐用 Suno 单独做。依赖 T67 的画面。
  - 2027-01-01：配乐 “Clean Divider II”（Suno，2c576dd4，96 BPM）。审查第 1 轮后加了 crates.io 安装一场，用上架后真实的 `nsh add` 输出；第 2 轮 PASS。成片 60 秒、3600 帧、1920 x 1080、60 fps、h264 与 aac、−14.0 LUFS、峰值 −3.2 dBFS。MP4 与 SRT 已附到 v0.3.0 的 Release，散列与过审的一致（71f92f72、da2a0d76）。
