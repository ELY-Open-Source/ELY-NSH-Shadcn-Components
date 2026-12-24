# 组件约定

标杆在 `crates/ely-shadcn/src/styled/`：`button.rs`、`icon_button.rs`、`badge.rs`、`card.rs`、`text_field.rs`、`select.rs`、`checkbox.rs`、`radio_group.rs`、`switch.rs`、`segmented_control.rs`、`tab.rs`、`tabs.rs`、`dialog.rs`、`tooltip.rs`、`kbd.rs`、`icon.rs`。写组件前先读同类标杆。

## 文件

- 组件文件首行 `//! NNNN Name: 一句话`，同文件一个 `#[component] pub fn Name`。
- 行为来自 `nsh_base` 或 `behavior/`。移植时不改行为、不改事件、不改 props 的含义。
- 组件只读 `tokens.rs`，不写颜色、尺寸、时长字面量。共用外观在 `styled/look.rs`。
- 注释与文档注释 1 行。文档注释写它是什么，不写参考图、不写工业风用语。
- 每个组件 props ≤ 8。外观只由自身 `Variant` 枚举控制，零值是默认外观。
- 别名在变体成员上声明：`/// Alias NNNN Name: 说明。`。40 个别名一个不能少。

## 外观

| 要做的 | 用 |
|---|---|
| 按钮、触发器 | `button()`，或对 `nsh_base::button()` 用 `button::face(el, variant)` |
| 图标按钮 | `icon_button()`，零值是 `Outline`；工具栏、行内、浮层里用 `Ghost` 加 `Small` |
| 输入框外框 | `text_field::field_box`、`field_height`、`entry`、`caption`、`hint_line` |
| 卡片、面板 | `look::card(view())` |
| 浮层 | `.popup_style(popup)`，进出场 `popup_away`；内边距自带 4pt，正文再加 `space::S3` |
| 菜单与列表行 | `.item_class(Some(row_states()))`、`.item_style(\|s\| row(s, size))`、`heading` |
| 模态遮罩 | `look::scrim()`，面板用 `look::appear` 进场 |
| 文字 | `typeset(text(..), text::BODY)`，字号字重只取 `tokens::text` |
| 数字读数 | 加 `.tabular_nums()`；代码、标识符用 `text::MONO` 或 `text::CODE`；按键图例用无衬线体，见 `kbd.rs` |

- 页面留白靠间距，不靠线。同级间距 8，分组间距 16 或 24，卡片内边距 24。
- 边框 1pt，颜色 `color::border()`；输入框边框 `color::input()`。不用 `foreground` 画边框。
- 圆角：标记与行 `SM`，控件 `MD`，浮层与小卡片 `LG`，卡片与对话框 `XL`，药丸与头像 `FULL`。
- 阴影：控件 `XS`，卡片 `SM`，浮层 `MD`，对话框与通知 `LG`。
- 颜色只表达含义。选中、开启、进度用 `primary`；成功、警告、错误用 `success`、`warning`、`destructive`；次要文字用 `muted_foreground`。`primary` 不当文字颜色用。
- 状态底色用同色加 `tokens::opacity::TINT`：`color::success().opacity(opacity::TINT)`。透明度系数只取 `tokens::opacity`。
- 图标用 Lucide 字形，16pt 为主，颜色跟随文字。
- 文字用句首大写，不转大写。
- 传闭包的样式总是盖过传值的样式，与书写顺序无关。`face`、`field_box` 等共用函数传的是闭包，覆盖时也传闭包：`.px(|| space::S0)`。

## 状态

| 状态 | 写法 |
|---|---|
| 悬停 | 底色 `color::accent()`；实心按钮降到 90% |
| 按下 | `scale` 0.98，只用于按钮 |
| 键盘焦点 | `.focus_visible(ringed)`；组合件用 `.group()` 加 `.group_focus_visible(ringed)` |
| 禁用 | `.disabled_style(dimmed)`，整体 50% 透明；不换颜色、不用虚线 |
| 错误 | `.style_when(invalid, wrong)`，文字用 `destructive` |
| 选中的行 | 右侧对勾；导航项用 `accent` 底加 500 字重 |
| 打开的按钮 | `accent` 底加 `primary` 边框，文字由 400 变 500 字重 |

`nsh_base::checkbox()` 自带一个 indicator 节点：方框放进 `.indicator(..)`，不要当子元素，否则左边多出一个间距。

选中项被 app 删掉或失去名称时，组件改显示现有的一项，不上报：变化来自 app 自己，下次操作会带上正确的值。`PickerWheel` 例外，滚轮会真的转到另一项，停下时上报一次。

## 动效

- 颜色与阴影：`state_transition`；带缩放的按钮：`control_transition`。变换绑定了动画值的元素只能用前者。
- 滑块、指示条、对勾：`motion::spring(&v, to, motion::SNAP)`；面板、重排：`GENTLE`。
- 进场 `motion::OUT`，离场 `motion::IN`。跟手拖动不做缓动。
- 只动画 transform 与 opacity，不动画布局。时长经 `motion::duration` 或 `animate`，减少动态效果时为 0。

## 工业风换法

| 上游写法 | 换成 |
|---|---|
| 反色深底面板（示波器、电平表、终端） | `card` 表面加 1pt 边框；波形用 `primary` 或 `chart_1`，网格用 `border` |
| 斜线底纹、角标括号、刻度装饰、通风槽 | 删掉，用间距与 `muted` 底色 |
| 实心方块指示、LED 点 | 6–8pt 圆点；未亮 `muted`，点亮 `primary` 或 `success` |
| 2pt 粗框、方角 | 1pt 边框加圆角 |
| 选中变墨块 | `accent` 底，或轨道上的浮起滑块 |
| 点阵字、全大写等宽标签 | Geist，句首大写 |
| 括号前缀 `[!]`、`//` 分隔 | 图标，或 `·` |

硬件类组件（0301–0360）保留操作方式与读数，画成干净的矢量控件：圆形旋钮是 `card` 面加边框与浅阴影，数值弧用 `primary`，轨道用 `muted`，刻度细而少。

图表：曲线 2pt，网格与轴用 `border`，轴文字 `CAPTION` 加 `muted_foreground`，柱顶圆角 `SM`，系列颜色按 `chart_1..5` 固定顺序，两个以上系列要有图例，图例与读数的文字不用系列色。

## 无障碍

- 交互组件都有 role、label、键盘操作。触屏目标 ≥ 44pt：`touch_slop`、`touch_height`、`touch_min`。相邻的目标没有外扩余地，用后两个。
- 没有名字的控件不出现：可选文案缺省时用 `look::named` 去掉控件。只给指针用的按压面写 `.focusable(false)`，不写 role。
- 状态不只靠颜色：配图标、文字或形状。

## 测试与 demo

- 测试在 `crates/ely-shadcn/tests/ui/<snake>.rs`，`start::<Probe>()` 在手机宽度检查每个可按视图的 role、label、键盘可达、触控目标、越界、断词、换主题不重建。改外观后同步改断言，不删测试、不放宽检查。
- 检查写在 `tests/ui/harness.rs`，每条规则有反例测试。自己不是焦点停留点的控件，由骨架另起一份组件，用 Tab 和方向键实际走到才算可达。只有一项的列表按键没有别处可去，测试数据至少给两项。盲区：绑定的位移值读不到，靠位移摆放的控件不查重叠；长列表里滚出画面的选项不走。
- demo 在 `gallery/demos/<Name>.tsx`，导出 `Demo`，用 `Section` 分 Variants、Sizes、States。demo 只展示组件，不堆说明文字；调试读数（`Last: ..`）能去就去。
- 文案在 `gallery/copy/<group>.ts`，来自 writer，原样写入。
- 生成物 `manifest.json`、`gallery/pages.ts`、`ely/aliases.tsx` 由 `python tools/manifest.py` 写。
- 看图：`nsh run --target web --port N` 起服务，`node tools/shots.mjs http://127.0.0.1:N/ .tmp/shots 0001,0002`，加 `--phone` 看手机宽度，`--click "Label"` 打开浮层，`python tools/sheet.py` 拼图。
