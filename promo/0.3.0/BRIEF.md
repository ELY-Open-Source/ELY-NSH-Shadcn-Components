# 0.3.0 更新视频

60 秒，1920 x 1080，60 fps，h264 加 aac，响度 −14 LUFS。样式照本库网站与 `style/tokens.json`，结构参照 `promo/0.2.0/`。画面取自 0.3.0 的真实画廊与应用。字幕中英同屏，writer 写，原样用。

| 场 | 秒 | 小节 | 画面 |
| --- | --- | --- | --- |
| 1 | 0–5 | 1–2 | 开场：库名、0.3.0、NSH 0.12.0 |
| 2 | 5–15 | 3–6 | 320 个主组件在 0.3.0 画廊里的截图铺成墙 |
| 3 | 15–27.5 | 7–11 | 代码、查找替换、Markdown 三个编辑器，各真的键入一次 |
| 4 | 27.5–35 | 12–14 | SplitPane：真的拖动分隔条，旁边是测试里读到的角色 `splitter` |
| 5 | 35–42.5 | 15–17 | 界面测试的真实输出：1242 过、0 败 |
| 6 | 42.5–52.5 | 18–21 | 前半：升级三步，真实命令；后半（47.5 起）：从 crates.io 安装的真实输出 |
| 7 | 52.5–60 | 22–24 | 片尾：库名、`v0.3.0`、地址、MIT |

成片：`ely-nsh-shadcn-0.3.0-update.mp4` 与同名 `.srt`，附到 v0.3.0 的 Release。

## 字幕

1. 0.3.0 发布，适配 NSH 0.12.0 / v0.3.0: updated for NSH 0.12.0.
2. 320 个主组件已在 NSH 0.12.0 重建，用法不变 / 320 primary components rebuilt on NSH 0.12.0; same usage.
3. 代码、查找替换、Markdown 编辑器换用新事件，对外不变 / Code, Find & Replace, Markdown: new internal change events.
4. 分栏拖动条现以“分隔条”报给读屏 / SplitPane divider now reports as splitter to screen readers.
5. 界面测试 1242 过 0 败（Linux 与 Windows） / UI tests: 1242 passed, 0 failed on Linux and Windows.
6. 42.5–47.5：升级三步：NSH CLI 0.12.0、检出 v0.3.0、对齐 nsh-* / Upgrade: NSH CLI 0.12.0, checkout v0.3.0, bump nsh-* deps.
   47.5–52.5：现已上架 crates.io：运行 nsh add ely-nsh-shadcn，无需子模块 / Now on crates.io: run nsh add ely-nsh-shadcn, no submodule.
7. ely-nsh-shadcn v0.3.0 · elynsh-shadcn.elydora.com · MIT（中英同一行）

## 配乐

为这一支单独做：Suno v6.1，“Clean Divider II”，96 BPM，D 大调，纯音乐，曲子编号 2c576dd4-7d02-423b-941b-0564d9a99854，由维护者的 Suno 账号生成。开头裁去 0.08 秒，使小节线落在 0、2.5、5……秒；各场都在小节线上切换。
