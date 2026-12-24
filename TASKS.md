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

- A17 用户反馈（2026-12-23）：线上仍是旧的工业风。原因有二：正式域名停在 T02 的移植版；组件外观此前没有对照 shadcn 源码。自此以 `shadcn-ui/ui` 主干的 `apps/v4/registry/new-york-v4/ui`（官网当前启用的 New York 风格，圆角基准 0.625rem）为准，用官网 `/view/new-york-v4/<示例>` 实测对数；每合并一批就部署一次。
- A18 T11、T13、T14、T16–T20 的并行 Agent 随用户打断停止，不重启，余下由 main 完成。
- A19 NSH 0.10.1 的提示框没有箭头接口，Tooltip 不画箭头，与 shadcn 有这一处差别。
- A20 本轮（2026-12-23）从 `next` 分支续跑：T11–T20 的在制品与网站分支都已并入 `next`，未审查，另有 0331–0342 一批未提交。取代 A18：用户要求并行，本轮子 Agent 总数 ≤ 15。
- A21 名为 advisor、reviewer、writer 的 pane 属于 `refect` 项目的会话，不占用；本项目用 `shadcn-advisor`、`shadcn-reviewer`、`shadcn-writer`。
- A22 用户给的三台机器：7888 就是本机；Mac 与 Omarchy 已有 huacnlee/cargo 0.103.0-4，`stable` 已是 1.100.1，target 齐全。两台的默认工具链是别的项目钉住的版本，未改。Omarchy 磁盘只剩 6 GB，不在上面做完整构建。
- A23 基线（`next`，2026-12-23）：`tools/ci.py` 37.5 秒，其中 `check_access` 35.9 秒；headless 测试编译 58 秒、运行 12 秒，27 条失败；残留检查 110 处；硬编码 3 处、无障碍 4 处；线上首页传输 5.2 MB、首次绘制 0.6–0.9 秒，画廊 4.2 MB、1.0–1.4 秒；仓库 61,288 行（`main`，扫描含 Rust、Python、TS）。
- A25 advisor 拆分评审（2026-12-23，第二次）全部采纳。行数口径：`git ls-files` 里的 rs、py、ts、tsx、mjs、js、css、html、json、md、yml，不含锁文件与 `gallery/reference.json`；T23 后重量。
- A24 减半的边界：`styled/` 六行窗口的重复率为 437/49,654，重复代码很少。减行靠删生成物入库、死代码、合并样板，不靠压缩排版，不删功能与测试覆盖。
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

- [!] T10 按钮、开关与勾选、数值输入、导航原子（0001–0012、0041–0058、0111–0120）。第 3 轮审查仍拒 2 条（0058 的加号步进与数值吸附），已按审查依据改正并补测试，未复审；随 T21 复审。
以下 T11–T20 已在 `next` 有在制品。reviewer 逐条过审，条目之间串行，条目之内并行。

- [x] T23 并轨：`next` 与未提交的 0331–0342 并入 `main`；`check_access` 改成每文件分词一次，输出与旧版逐行相同；部署一次。
- [!] T24 27 条失败测试按根因修复，`reference.json` 更新，CI 通过。三轮未过。第 3 轮四条（骨架把可聚焦兄弟算作可达、甘特条缺 `bar` 时无名、未保存标签双圆点、`icon_picker` 测试注释过期）已在打回后修复并加测试，未经复审，随 T21 复审。
- [ ] T50a 审计：代码、工具、文档、配置逐块只读，发现写入 `docs/audit.md`。
- [ ] T52a 机械删除：死代码、无用文件、过期文档；重量基线。
- [!] T18 图表、波形与信号、面板结构（0211–0230、0343–0360）。三轮未过。第 3 轮五条未修，随 T21 修复并复审：
  - `spectrum_analyzer`：频带为正无穷且被选中时，提示框和读屏显示 inf；探针未选中频带。
  - `sample_slicer`：触屏标记的上方触控区被滚动容器裁掉 7pt，实际 37pt；骨架的 `reach` 遇滚动容器即停，查不到。
  - `grid_label_strip`：触屏宽 400pt、八个单字符名称时，每个按钮宽 43pt，不足 44pt。
  - `funnel_chart`：`[+∞, 1]` 选第二阶段显示下降 100%；`[1, +∞]` 显示 "+–"。
  - `mode_selector`：`modes` 含空名称时仍有无名按钮。
- [!] T19 编辑器、音序与节奏（0255–0268、0331–0342）。三轮未过。第 3 轮七条未修，随 T21 修复并复审：
  - `formula_input`、`spreadsheet_grid`：三个 `1e308` 加三个 `-1e308`，和与平均值留下舍入残差，应为零。
  - 同两处：三个 `f64::MAX` 的平均值先除后加仍溢出，显示 `–`。
  - `formula_input`：`RMS(0/0)` 被判为有效并提交 0；取最大值时忽略了 NaN。
  - `terminal_view`：窗口缩窄时 NSH 截断原行，草稿后半段从屏上消失，未重写。
  - `loop_brace`：触屏内宽 160pt、总长 4、循环 `[1,3]` 时，循环体可拖的几段都不足 44pt；枚举测试去掉了 160pt 的样例。
  - `keyboard`：按住琴键时宽度跨过单双八度的阈值，琴键重建，音符不能释放。
  - `song_arranger`：聚焦长 32 的唯一曲段，清空轨道后按方向键，`clamp(0, -16)` 崩溃。
- [!] T20 物理控件、显示器与仪表（0301–0330）。三轮未过。第 3 轮六条未修，随 T21 修复并复审：
  - `dial.rs`、`scrubbable_number`：拖动后回到原档，回调被跳过，`dragging` 仍为真，逐帧读取不停。
  - `dial.rs`：范围 `0..0.7`、步长 `0.2`，除法得 `3.4999999999999996`，末档取成 `0.6`，End 到不了 `0.7`。
  - `dial.rs`：范围 `±3e23`、步长 `5e22`，第六档应为零，得 `-33554432`。
  - `dial.rs`：连续旋钮范围 `0..1`、初值 `0.1`，拖回原处反算为 `0.10000008`，误报变化。
  - `knob`：范围 `0..1`、步长 `0.7` 只有两档，却画四等分刻度，`0.7` 处没有刻度。
  - `tests/ui/main.rs`：两个没有 Press 监听的同级输入框完全重叠时，`whole` 也豁免；判断没有要求存在 PanEnd。
- [!] T11 文本输入、选择、日期时间（0013–0040、0199–0210）。三轮未过。第 3 轮六条未修，随 T21 修复并复审：
  - `select`：已选项名称变空白或被删除时，清空按钮仍在，但 Delete、Backspace 失效，触控留宽消失。
  - `cascader`：触屏展开 A→B 后 B 的子项全变空白，`trail` 仍留 B，第一次按返回画面不动。
  - `tree_select`：叶子内部视图另有 `on_press`，无角色，未声明 `focusable(false)`；`blank.rs` 只查缺名。
  - `masked_input`：掩码 `#1##`、数字 `23`，在开头插入 `9` 得到 `921`，应为 `923`。
  - `date_picker`：范围只有结束日期时，框里有日期、有留空，但没有清空按钮，Delete 无效。
  - `segmented_control`：`frames` 只增不删，换过的选项名一直占内存。
- [!] T12 显示与排版、反馈与状态（0059–0086）。三轮未过。第 3 轮三条未修，随 T21 修复并复审：
  - `tag`：触屏 160pt 不换行的一行里放三个可删除标签时，外层收缩到约 38pt，删除热区重叠约 6pt。
  - `tag`：`label` 为空白、`remove` 为 `{label}` 时，替换后的名字为空白，仍有无名删除按钮。
  - `tooltip`、`indicator`：`label` 为空白时按钮无名；`tight.rs` 用 `start_desktop`，不查无名控件。
- [x] T13 媒体与图像、布局、文件与上传（0087–0110、0245–0254）
- [x] T14 表单、移动端（0121–0140、0293–0300）
- [!] T15 数据展示、桌面与窗口（0141–0162、0283–0292）。三轮未过。第 3 轮七条未修，随 T21 修复并复审：
  - `keyboard_shortcut_help`：搜索文案为空白时，按键监听区域内没有可聚焦视图，Tab 进不去，`Ctrl+F5` 不点亮任何行。
  - `dock_layout`：触屏两个可关闭的单字母面板，关闭按钮占 44pt，切换区域只剩约 26pt。
  - `pivot_table`：按第二列排序后删除该列，合计列顶替原索引，旧排序变成按合计排序；新增列时反向发生。
  - `comparison`：推荐项名称为空白时徽章已隐藏，长推荐文案仍撑宽所有产品列。
  - `kpi_strip`、`timeline`：无名条目的数值或时间仍参与测宽。
  - `status_bar`：320pt 下 48 个 W 的消息占满整行，读数按钮没有空间。
  - `json_viewer`：320pt 下嵌套 20 层，缩进达 332pt，末层被裁掉，不能横向滚动。
- [!] T16 导航、通信与协作（0163–0180、0269–0282）。三轮未过。第 3 轮一条未修，随 T21 修复并复审：
  - `chat_thread`：A 已读，B、C 未读；一次更新撤回 A，并在 B 前载入另一作者的旧消息 X，`fresh` 返回 3，应为 2。`x > 0` 把已撤回的消息也算作保留；枚举测试沿用同一判定，查不到。
- [!] T17 浮层与对话、媒体播放（0181–0198、0231–0244）。含 Carousel 与 ImageGallery 的宽度反馈崩溃，附回归测试。三轮未过。第 3 轮一条未修，随 T21 修复并复审：
  - `image_cropper`：320×240pt 画面、框贴右下角且边长为 48pt 时，左上手柄的中心落在右下角热区的起点，按住它拖动的是右下角；`16:9` 贴底时纵向相同。命中区间左闭右开，性质测试用了闭区间，查不到。
- [ ] T22 对照官方源码的汇总表：核对本身是 T11–T20 每批的过审标准（高度、内边距、圆角、边框、字号、阴影、悬停、深色取值，差值为 0 或写明原因）。
- [ ] T21 全库检查：`tools/ci.py` 第 1–5、12 项通过，`UNSIZED` 与 `RESTYLING` 删除；360 页逐页打开无错误；复审 T10、T24、T18、T12、T11、T15、T16、T17、T19、T20 的 `[!]`。各批留下的待修：
  - 全库按"去空白后判断"检查决定控件去留的文案；骨架检查相邻热区重叠，`reach` 不止于滚动容器。
  - `gantt_chart` 每天一个视图，跨度大时卡死；`diff_viewer` 的比较表按行数乘积增长。
  - `piano_roll` 的音符不能用键盘移动。
  - A29：`search_field`、`find_replace`、`spotlight` 外框的 `Search` 角色在网页上读成无名搜索框。
  - `sort_menu`、`search_bar`、`survey_question` 的选中项消失时只改显示、不上报；`picker_wheel` 已改为上报一次，规则要统一。
  - `json_viewer`、`code_editor` 自己的“已复制”提示在值换掉后仍显示到时限；`app_switcher` 等的选中项消失时只改显示、不上报。
  - `nsh test` 的日志里有“在组件体里写信号”的警告，来源未查。

## §3 网站

在制品已在 `next` 并已上线：T30–T36、T38。逐条过审后勾选。

- [ ] T30 骨架：Vite、TypeScript、主题变量、Lenis、导航。
- [ ] T31 `crates/spectra`：二维光谱光线追踪，Snell、Fresnel、色散、CIE 配色、光程；单元测试；Worker。实现完成，待 reviewer（A28）。
- [ ] T32 真实组件表面：iframe → WebGL 纹理与命中，CSS `matrix3d` 降级。
- [ ] T33 首屏：光束飞行、玻璃色散、真实组件受光、跟随指针的透镜。
- [ ] T34 光谱仪：360 块刻有组件的玻璃片，按波长排列，可滚动、拖动、键盘操作，当前片换成真实组件。
- [ ] T35 解剖：真实组件按像素、布局、语义、触控分层展开。
- [ ] T36 滤光轮：24 套主题，整页与真实组件同步切换。
- [ ] T37 组装：由组件库拼成的完整仪表盘，飞入、归位、可操作。文案已有 `dashboard_title`、`dashboard_body`。
- [ ] T38 合光：光谱合成白光，打开画廊；页脚；社交卡片。
- [ ] T39 质量：落地页与 `/gallery/` 的帧率、手机、减少动态效果、无 WebGL、无障碍、三引擎、三视口、light/dark。WebKit 的透视在 Mac 上验证。已做：三引擎、三视口、明暗、减少动态效果、没有光的版本、axe 都在 `site/e2e`；本机 1440×900 全程滚动 p95 16.8 ms、中位数 16.7 ms，超过 25 ms 的 4 帧（2026-12-23）。未做：手机实机、Mac 上的 WebKit 透视、画廊帧率。

## §3b 全项目治理（PRD §1 追加，验收 13–17）

- [ ] T50 审计的发现全部处理；README、`agents.md`、`docs/` 与代码再核一遍。
- [ ] T51 提速：`ci.py`、测试、构建、画廊与首页加载，逐项量、改、再量。页面加载随 T39。
- [ ] T52 删减：合并测试与 demo 的样板；每删一批跑全部检查，不删覆盖。
- [ ] T53 性质测试：从 git 历史、审查记录与回归测试整理缺陷清单，每条写成性质测试。
- [ ] T54 不变量：列出隐含不变量；`spectra` 的不 panic、不越界、波长映射、`sqrt` 参数非负用 Kani 证明（CI 上跑），有限域穷举，其余用性质测试找反例；反例当缺陷修。追踪器部分完成，待 reviewer（A28）；组件库部分未做。

## §4 交付

- [ ] T40 端到端测试并入 GitHub Actions；含画廊文档加载失败后重试、启动期间到达的 `stage.set` 不被覆盖（两者 `nsh test` 测不到）。`site/e2e` 已有画廊、光线、落地页三组，CI 任务 `browser` 已加，待 reviewer（A28）。T37 合入后补仪表盘。
- [ ] T41 正式部署，线上端到端测试通过。
- [ ] T42 README 中英文；核对 `agents.md`。
- [ ] T43 终审：advisor 终审，按 PRD §6 输出核对表，单列 `[!]`。
