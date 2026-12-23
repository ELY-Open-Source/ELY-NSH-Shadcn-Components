# 隐含不变量

代码依赖、但类型没有写明的条件。每条写明由什么保证：

- **证明**：Kani 对全部输入成立，跑法 `cargo kani --manifest-path crates/spectra/Cargo.toml`，本机 78 秒。Kani 的中间结果 NaN 检查已关：这些证明的输入含 NaN 与无穷，结果由断言排除 NaN。整数溢出与下标越界仍会查出。
- **穷举**：定义域有限，逐个检查。
- **性质测试**：固定种子的随机输入，`cargo test -p spectra`。它找反例，不等于证明。
- **编译期**、**入口**：不成立就编译不过，或在数据进来时报错。
- **端到端**：`site/e2e` 在 Chrome 里测构建好的页面，`pnpm test`；`SITE=<网址> pnpm test` 测线上。

## 追踪器 `crates/spectra`

### 求交

| # | 不变量 | 保证 |
|---|---|---|
| S1 | 一条直线穿入闭合轮廓的次数等于穿出的次数，光线不会从两段的接缝漏过 | 证明 `a_piece_leads_in_and_out_by_the_sides_of_its_ends_alone`：每段的穿入数减穿出数只取决于两端在光线的哪一侧。相邻两段共用同一个端点，首尾相加为 0。8 段的闭合轮廓另有 `a_closed_outline_leads_in_as_often_as_out`，真实形状有性质测试 `a_ray_crosses_every_outline_as_often_in_as_out` |
| S2 | 直线与曲线的交点落在两端之间 | 直线：证明 `a_line_is_crossed_between_its_ends`（有限的输入）。曲线：证明 `a_curve_is_crossed_between_its_ends` 只说明结果在 0 到 1 之间，位置由性质测试 `a_curve_is_crossed_where_it_meets_the_ray` 检查。圆角不保证，见已知误差 |
| S3 | 没有形状的空位不会命中，形状编号不越界 | 证明 `no_ray_crosses_a_place_without_a_box`。前提是视野内的距离有限，由 V3 保证 |
| S4 | 包围盒不漏表面，结果与逐段求交相同 | 性质测试 `the_boxes_lose_no_surface`。三分之一的光线水平或竖直，正好穿过端点 |
| S5 | 法线是单位向量，指向玻璃外 | 性质测试 `normals_are_unit_vectors_and_stand_on_the_outline`，误差 < 10⁻⁶ |
| S6 | 光线知道自己在哪几块玻璃里。前提：光束从所有玻璃之外出发 | 性质测试 `a_ray_knows_the_glasses_it_runs_in`：每走一步核对玻璃的集合，并查有没有在原地反复进出同一块玻璃。另有 `a_surface_left_behind_is_not_met_again`、`a_ray_that_slips_past_a_tip_is_not_in_the_glass` |
| S7 | 嵌套的玻璃不超过穿过的表面数，记录不越界 | 证明 `a_surface_leads_in_or_out_and_the_nest_has_room_for_all_of_them` |
| S8 | 玻璃在轮廓以内，与轮廓画的方向无关 | 性质测试 `thin_outlines_have_their_glass_inside`；S6 的随机轮廓有一半反向 |

### 光学

| # | 不变量 | 保证 |
|---|---|---|
| O1 | 四种玻璃在 380–739 nm 的折射率在 1.3 到 2.5 之间，随波长下降 | 穷举 `every_glass_bends_shorter_waves_more_at_every_nanometer` |
| O2 | 表面反射的比例在 0 到 1 之间 | 证明 `a_surface_throws_back_no_more_than_all` |
| O3 | 开方的数不小于 0，折射角的余弦不是 NaN | 证明 `the_cosine_behind_a_surface_is_a_number_not_below_zero`。求交处先与 0 取大 |
| O4 | 折射与反射保持单位长度，符合斯涅尔定律，光路可逆 | 性质测试 `light_keeps_snells_law_at_any_angle_and_finds_its_way_back` |
| O5 | 360 个波长合起来是白色，各分量不为负 | 穷举 `all_wavelengths_together_are_white` |
| O6 | 脉冲按群折射率行进，比同色光的波前慢 | 穷举 `a_pulse_is_slower_than_its_waves_by_the_slope_of_the_index`：四种玻璃逐纳米与折射率的斜率对照。光程由 `a_pulse_falls_behind_in_glass` 测试 |

### 光线与视野

| # | 不变量 | 保证 |
|---|---|---|
| V1 | 颜色编号小于 360 | 证明 `every_ray_has_a_color_of_the_table` |
| V2 | 随机数与均匀序列在 [0, 1) 内；任何种子都铺满波段与开口 | 证明 `a_share_is_below_one`，性质测试 `rays_fill_the_band_and_the_opening_whatever_the_seed` |
| V3 | 光线进出视野的距离有限且不为负 | 证明 `a_stay_in_the_view_is_finite_and_ahead` |
| V4 | 画出的线段落在光线上；在碰到第 14 个表面之前，视野内的部分全部画出 | 性质测试 `what_is_drawn_lies_on_the_ray_and_all_of_it_in_view_is_drawn`（没有玻璃的场景） |
| V5 | 线段坐标放得进 16 位 | 编译期：边距内的最大坐标小于 `i16::MAX` |
| V6 | 每批发出的光线数等于要求的数目，页面按它算亮度 | 性质测试 `a_batch_sends_as_many_rays_as_asked` |

### 与页面的约定

| # | 不变量 | 保证 |
|---|---|---|
| P1 | 一条线段 12 字节 | 编译期 |
| P2 | 记录完整，数都有限，玻璃编号有效，路径不空且首尾相接，边长不为负 | 入口：`numbers::shapes`、`numbers::beams` 报错，测试 `numbers_that_make_no_scene_are_refused` |
| P3 | 页面运行的 wasm 出自这份源码 | wasm 与配色表不入库：检查类型、开发、构建时由 `tools/light.mjs` 现编。SIMD 版与普通版逐位相同：`crates/spectra/golden.txt` 的场景由 `cargo test` 与 `tools/light.test.mjs` 各算一遍，哈希相同。光束都是水平的：斜光束要用各平台不同的 `sin`、`cos` |
| P4 | 任何一个追踪器停下，或画布丢失，页面就熄灯并换成没有光的版本；画布恢复后重新点亮。2.5 秒还没有追踪器就绪，先用没有光的版本，光到了再点亮 | 端到端 `without its tracer…`、`one tracer that fails…`、`a lost canvas…`、`light that comes late…` |
| P5 | 画面没有变化时，画过 240 帧或过了 10 秒，追踪器就停工；有变化就继续。只数画过光的帧，至少 8 帧 | 端到端 `the light rests once nothing changes…`、`light that comes late…` |
| P6 | 文字先画出来，再准备绘制 | 端到端 `the words are painted before anything is set up to draw` |
| P7 | 终章相邻的光束相隔 1° | 端到端 `the beams of the finale stand a degree apart…`，手机与桌面两种比例 |
| P8 | 组件在网页上需要的数据都在 | 端到端 `every component opens…`（任何请求失败都算错误，预览服务对不存在的文件返回 404）、`the emoji picker has its emoji`。组件自带的表情与框架的一致：`the_web_has_the_emoji_of_the_framework` |
| P9 | 缩放页面后，光仍在文字处压暗 | 端到端 `zoomed in, light is dimmed where the words are` |

## 找到的反例

测试先在改动前的代码（`e715242`）上跑。以下都已修，左列是现在守住它的不变量。

| # | 反例 | 影响 | 根因与处理 |
|---|---|---|---|
| V4 | 光束从视野外较远处射入，起点坐标超出 16 位被截断，线段画歪 | 终章的 360 束光本应相隔 1°：手机上是 0.47°–1.48°，最多偏 7.0°；桌面上按钮靠下时最多偏 14.0° | 只裁了终点。现在起点也裁到视野边距 |
| S6 | 0.01 pt 之内的第二个表面被跳过 | 含紧贴形状的随机场景里，2,092,343 段中 68,241 段记错 | 求交靠距离阈值防止重复命中。改为按“从哪一侧穿过”判断 |
| S6 | 光线刚经过的表面还在舍入误差之内，被当作新的出口（独立审查发现，上一条修好后仍有） | 每 450 万条光线，在页面的 0、12,000、30,000 pt 处各有 10、59、125 条记错 | 离得太近、分不清先后时，看更远处：穿出多于穿入，光线就还在里面 |
| S6 | 光线擦着尖角射入，折射后的方向错过整块玻璃，却一直被当作在里面（独立审查发现，上一条修好后仍有） | 同上三处各有 0、13、32 条（审查用的页面形状）；1、1、4 条（测试的随机场景） | 接下来的表面不属于所在的玻璃时，用前方的几何核对一次。测试的随机场景里现为 0、0、0 |
| S4 | 水平或竖直的光线压在包围盒边上时，`0 × ∞` 得 NaN | 整个表面漏掉 | 包围盒按舍入误差放宽 |
| S3 | 光线方向为 NaN 时，普通版判定命中空位，`nearest` 越界崩溃；SIMD 版不会 | 只影响测试与证明所用的版本 | 两版对 NaN 的比较不同。普通版改用与指令相同的比较 |
| S5 | 圆角处的法线长度最多偏 7%，53,177 次中 63 次偏差超过 10⁻⁴ | 折射角有误差 | 大数相减。改用圆心到光线的垂足计算 |
| S8 | 按控制点连成的多边形算面积，薄的轮廓内外颠倒（独立审查发现） | 数字 3、6、0 未受影响 | 改用曲线的真实面积 |
| V2 | 种子 ≥ 2²¹ 时所有光线重合，2¹⁶ 时只剩 32 种颜色 | 页面只用 1–4，未受影响 | 乘以 2³² 后超出 `f64` 的精度。序列改用 64 位整数 |
| P2 | 残缺的记录以 0 补齐；−1 号玻璃与 NaN 变成 0 号玻璃（后者由独立审查发现） | 会画出错误的形状 | 入口处报错 |
| O6 | 脉冲按相折射率行进 | 玻璃里的脉冲画得太快：N-BK7 在 587.6 nm 应为 1.541 倍光程，原为 1.517 倍 | 光程改用群折射率，折射仍用相折射率 |
| P4 | wasm 加载失败、中途报错或画布丢失，页面收不到；只有一个追踪器失败时，两种版本同时出现（后者由独立审查发现） | 首屏没有光，也不换版本 | Worker 里的拒绝重新抛出，页面监听 `error`、`webglcontextlost`、`webglcontextrestored`，熄灯时停掉全部追踪器 |
| P5 | 画面静止时追踪器仍满速运行 | 首屏静止 12 秒后，页面占 1.51 核，图形进程 0.19 核 | 240 帧没有变化就停工。现为 0.07 与 0.01 核 |
| P5 | 停工按经过的帧计数：网速慢时，光还没到就停了（上一条的修法引入，独立审查发现，上线约一小时） | 400 kbit/s、延迟 800 ms 时，页面一直没有光 | 只数画过光的帧 |
| P9 | 缩放后像素尺寸不变，比例没有更新（独立审查发现） | 1440×900 放大到 150% 时，压暗的位置偏 375 像素 | 尺寸不变也更新比例 |
| P6 | 脚本先建 WebGL，再画文字 | 首次绘制前阻塞 86 ms，本机首次绘制 156 ms | 浏览器报告首次内容绘制后才运行脚本。现为 0 ms 与 104 ms |
| P8 | 网页版的表情数据没有发布 | 线上 EmojiPicker 是空的，一个表情也没有；在网页上使用它的应用都会这样 | `nsh package` 只在 TSX 用到框架自己的选择器时才发布这份数据。组件改为自带 |

## 已知误差

- S6 是测试，不是证明。三处各 450 万条光线没有记错，场景含尖刺、圆环和紧贴的形状。
- 两块折射率不同的玻璃紧贴时，中间算作零厚度的空气。每百万条光线约有 150 条在其中来回反射到上限。页面上紧贴的控件折射率相同，没有这个问题。
- 光线碰到 14 个表面后停止。首屏有 10.5% 的光线停在视野内（独立审查实测）。
- 光线擦过圆角时，交点可能越过圆角的端点：页首最多 0.12 pt，y = 41,000 处最多 0.68 pt（独立审查实测）。
