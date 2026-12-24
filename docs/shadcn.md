# 与 shadcn/ui 的取值对照

基准：`shadcn-ui/ui` 提交 `c257f68` 的 `apps/v4/registry/new-york-v4/ui`，共 61 个文件，圆角基准 0.625rem。

范围：默认外观、默认尺寸的高度、内边距、圆角、边框、字号、阴影、悬停和深色取值。其余外观和尺寸不在表内。单位 pt，等于官方的 px。官方一侧抄类名原文。数值读自源码，没有在浏览器里实测。

共同差异，下表不再重复：

- **透明边框**：Button、ToggleButton、Kbd、Tooltip 没有可见边框时留 1 的透明边框，官方这几个不留。
- **浅色底**：输入框、选择框、复选框和单选框在浅色下用不透明的 `background`。官方用 `bg-transparent` 或不写底色。
- **图标**：最小 16。官方有 `size-3`、`size-3.5` 和 14 的图标。
- **行高**：只取字阶，14 的字行高 20。官方有 `leading-none`、`leading-snug` 和 `text-sm/relaxed`。
- **屏宽**：不读屏宽断点。官方有 `sm:`、`md:` 的地方，下表写明我们取哪个值。
- **触屏**：触控目标不小于 44，行高与热区随之加大（`PRD.md` §6 第 5 条）。
- **对比度**：`muted-foreground` 与 `ring` 只调明度，满足 4.5:1 与 3:1（`TASKS.md` A6）。
- **深色的危险底色**：`destructive_fill` 是不透明的 `#b3262b`。官方是 `dark:bg-destructive/60`。

| 官方 | 我们 | 差异 | 原因 |
|---|---|---|---|
| button | Button、IconButton、LinkButton | LinkButton 的字用 `foreground`，官方 `text-primary`；`Outline`、`Ghost` 悬停时字色不变，官方 `hover:text-accent-foreground` | 15 套深色、2 套浅色主题的 `primary` 作文字不足 4.5:1；悬停只换底色 |
| button-group | ButtonGroup | 有底色的按钮之间留 1，官方不留 | 没有可见边框的相邻按钮靠这条缝分开 |
| badge | Badge | 没有悬停，官方 `[a&]:hover:bg-primary/90` | 官方只对链接生效，Badge 不能按 |
| card | Card | 范围内未见差异 | |
| input、input-group | TextField、InputAffix | 字号 14，官方 `text-base md:text-sm` | 取 `md:` 的值 |
| native-select | NativeSelect（Select 的外观） | 弹出列表由组件画，官方由系统画 | 各平台用同一套外观 |
| label、field、form | Label、FormField、FieldSet | 标签与控件间距 8，官方 form 是 `gap-2`，field 是 `gap-3` | 取 form 的值，TextField 自带的标签也是 8 |
| textarea | TextArea | 默认四行，桌面高 96、纵向内边距 7，官方 `min-h-16 py-2`；字号 14，官方 `text-base md:text-sm` | 一行时与 TextField 同高；字号取 `md:` 的值 |
| select、combobox | Select、Combobox | Combobox 的弹层用 1 的 `border` 边框，官方 `ring-foreground/10` | 与其他弹层共用 `popup` |
| checkbox、radio-group | Checkbox、RadioGroup | 勾号 16，官方 `size-3.5` | 图标最小 16 |
| switch | Switch | 高 18，官方 `h-[1.15rem]`，即 18.4 | 取整 |
| tabs | Tabs、Tab | 标签高 30，官方 `h-[calc(100%-1px)]`，即 29；未选中的字用 `muted-foreground`，官方 `text-foreground/60` | 上下各内缩 3；对比度由令牌校验 |
| toggle | ToggleButton | 选中时边框为 `primary`，官方没有；未选中字重 400，官方 `font-medium`；深色悬停为 50% 的 `accent`，官方 `hover:bg-muted`；悬停字色不变，官方 `hover:text-muted-foreground` | 选中不只靠浅底色区分；悬停与 `Ghost` 按钮共用 |
| toggle-group | SegmentedControl | 默认外观是轨道加滑块；`Outline` 外框圆角 10，官方 `rounded-md`；各项都有圆角，官方中间项 `rounded-none` | 默认外观取 tabs；滑块在各项之间移动 |
| dialog | Dialog | 关闭按钮是 32 的图标按钮，不透明度 100%，官方是 16 的图标、`opacity-70`；标题靠左，官方 `text-center sm:text-left` | 按压面更大；取 `sm:` 的值 |
| alert-dialog | AlertDialog | 图标底是 40 的圆、10% 的 `destructive`，官方 `size-16 rounded-md bg-muted`；窄屏图标与标题相距 16，官方 `gap-1.5` 加 `mb-2`，即 14 | 只有危险操作带图标；间距只取间距阶 |
| sheet、drawer | Drawer | 侧栏宽 85%、最宽 384，官方 `w-3/4 sm:max-w-sm`；底部最高 92%，官方 `max-h-[80vh]`；标题内边距左 16、右 8、上下 12，官方 `p-4`；把手 40×4、`input`，官方 `h-2 w-[100px] bg-muted`；底部标题靠左，官方 `text-center md:text-left` | 窄屏多留内容；关闭按钮的图标离右边 16；标题取 `md:` 的值 |
| popover | Popover | 标题与正文间距 12，官方 `gap-1` | 正文是 app 给的任意内容，不只是一行说明 |
| hover-card | HoverCard | 宽 320，官方 `w-64`；`Compact` 为 256 | 默认外观多正文与数字 |
| tooltip | Tooltip | 没有箭头，官方有 `size-2.5` 的箭头；最宽 256，官方 `w-fit` | NSH 0.10.1 没有箭头接口（A19）；长提示要换行 |
| dropdown-menu、context-menu、menubar | Menu、DropdownMenu、ContextMenu、MenuBar | 最小宽 224，官方 `min-w-[8rem]`、`min-w-[12rem]`；分组标题 12，官方 `text-sm`；危险项悬停底在深色下为 10%，官方 `dark:data-[variant=destructive]:focus:bg-destructive/20`；菜单栏内边距 3 加 1 的边框，官方 `p-1` 加边框 | 行内有快捷键；标题与 Select、CommandPalette 共用；悬停底明暗共用 `opacity::TINT`；菜单栏总高 36 |
| navigation-menu | MegaMenu | 按钮左内边距 12、右 8，官方 `px-4` | 右侧有箭头 |
| command | CommandPalette | 行高 32、图标 16，官方对话框里 `py-3` 加 20 的行高，图标 `h-5`；搜索栏 48，官方对话框 `h-12`、内嵌 `h-9`；输入框 44，官方对话框 `h-12`、内嵌 `h-10`；分组线上下留 4，官方不留 | 行与菜单共用；两种外观共用一条搜索栏 |
| breadcrumb、pagination | Breadcrumb、Pagination | 间距桌面 10、触屏 6，官方 `gap-1.5 sm:gap-2.5`，所以窄的桌面窗口与宽的平板各差 4；分隔图标 16，官方 `size-3.5`；翻页按钮是箭头，官方宽屏另有文字 | 按设备取值，不读屏宽；图标最小 16；翻页的文案由读屏读出 |
| avatar | Avatar、AvatarGroup、PresenceAvatars | 叠放重叠 4，官方 `-space-x-2`；计数放不下时圆加宽，官方固定 `size-8` | 重叠 8 会盖住字母；长计数会越出圆 |
| alert | Alert | 纵向内边距 6、首行高 32，官方 `py-3`、首行行高 20 | 首行与右侧 32 的按钮对齐 |
| empty | EmptyState | 内边距横 24、纵 48，官方 `p-6 md:p-12`；图标 20，官方 `size-6` | 横向取窄屏的值，纵向取 `md:` 的值；图标取默认档 |
| kbd | Kbd | 范围内未见差异 | |
| progress、slider | ProgressBar、Slider | 范围内未见差异 | |
| spinner | Spinner | 20，官方 `size-4`；`Small` 为 16 | 图标默认档是 20 |
| resizable | SplitPane | 分隔线上有短条，官方传 `withHandle` 才有把手，是带图标的方块 | 不悬停也看得出能拖 |
| chart | ChartTooltip、ChartLegend 与各图表 | 提示框底色 `popover`、阴影 `MD`、边框用 `border` 原值，官方 `bg-background shadow-xl border-border/50`；图例项间距 4、各带 8 的内边距，官方 `gap-4` | 与其他弹层同色；图例项可以按，要有悬停底 |
| item | List、MenuItem | List 的行横向内边距 12，MenuItem 横 8、纵 6、圆角 6，官方 `p-4 rounded-md` | List 与 DataTable 同为 12；MenuItem 取 dropdown-menu 的行 |
| attachment | FileCard、AttachmentBar | AttachmentBar 圆角 8、底色同输入框；FileCard 圆角 14、带 `SM` 阴影；官方 `rounded-xl bg-card`，没有阴影 | 附件条与输入框并排；FileCard 与 Card 共用外框 |
| bubble、message、marker | MessageBubble、ChatThread | 气泡连同旁边的时间最宽 88%，官方气泡 `max-w-[80%]`；分隔标记字号 12，官方 `text-sm` | 时间占用同一行，80% 在 320 宽的屏上会截断长单词；标记与时间共用一种字 |
| skeleton、separator | Skeleton、Divider | 范围内未见差异 | |
| calendar | Calendar | 星期名 12，官方 `text-[0.8rem]`，即 12.8；外框有圆角 10、边框、`card` 底色与 `SM` 阴影，官方是 `bg-background p-3` | 字号只取字阶；单独摆放时要有外框，`Ghost` 外观没有 |
| input-otp | OtpInput | 分隔图标 16，官方 24；两组相距 24，官方 `gap-2` 加图标，即 40 | 图标取最小档；320 宽的屏放得下六格 |
| table | DataTable | 单元格横向内边距 12，官方 `px-2`、`p-2`；数据行 40，官方 `p-2` 加 20 的行高；表头高 40 加 1 的下边框，官方 `h-10`，`border-b` 另算；另有圆角外框，官方没有 | 与 List 的行同为 12；行高取控件大号；外框裁住滚动的行 |
| scroll-area | ScrollArea | 滑块宽 6，官方 `w-2.5` 去掉边框与内边距，即 7；颜色为 50% 的 `muted-foreground`，官方 `bg-border` | 轨道宽 8，取间距阶；`border` 作滑块对比度太低 |
| sidebar | SideBar | 底色 `background`，官方 `bg-sidebar`；折叠按钮 32，官方 `size-7`；手机上宽 256，官方 `18rem`，即 288 | 主题没有 `sidebar` 颜色；图标按钮最小档是 32；侧栏与内容并排，288 在 320 宽的屏上只给内容留 32 |
| carousel | Carousel | 图片间距 8，官方 `pl-4`；另有分页条，官方没有 | 默认外观一次只露一张；分页条是上游行为 |
| sonner | Toast | 底色、字色、边框与圆角对应 `--normal-*` 和 `--border-radius`；尺寸没有对照 | 尺寸由 sonner 库决定，不在官方文件里 |

清单里没有对应组件的官方文件：accordion、collapsible、direction、message-scroller。aspect-ratio 对应 AspectRatio，只有比例，没有外观。官方没有对应物的组件只用同一套令牌，由 `tools/ci.py` 检查。
