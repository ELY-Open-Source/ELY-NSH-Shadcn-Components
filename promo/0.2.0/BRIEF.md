# 0.2.0 更新视频

60 秒，1920 x 1080，60 fps，h264 加 aac，响度 −14 LUFS。样式照本库网站与 `style/tokens.json`，不用上游那支的朱红点。参照：上游库 `video/UPDATE.md`（v0.2.1，60 秒，HyperFrames，成片附在 Release），再往后的版本没有更新视频。

画面取自 v0.2.0 的真实程序：画廊与网站取自发布版 `dist/`，第 6 场用同版组件库另打包。字幕中英同屏，由 writer 写，原样用。

| 场 | 秒 | 画面 |
| --- | --- | --- |
| 1 | 0–6 | 开场：库名、0.2.0、首个正式版 |
| 2 | 6–15 | 320 个主组件各自的截图铺成一面墙，数到 320 |
| 3 | 15–21 | 三个别名的页面：LinkButton、FloatingActionButton、EmailField，分别是 Button、IconButton、TextField 的变体 |
| 4 | 21–30 | 同一页先依次换 24 套主题的深色，再依次换浅色；不逐张明暗交替，免得闪 |
| 5 | 30–39 | 接入步骤中的一段：`nsh.json` 的两行与一句 `import`，旁边是画廊里的 Button |
| 6 | 39–48 | 修复：链接在上，紧挨着的禁用复选框在下，点链接的下缘仍生效 |
| 7 | 48–54 | 网站与画廊，地址 |
| 8 | 54–60 | 片尾：库名、`v0.2.0`、地址、MIT |

成片：`ely-nsh-shadcn-0.2.0-update.mp4` 与同名 `.srt`，附到 v0.2.0 的 Release。

## 字幕

writer 定稿（2026-12-29），原样用。

1. 首个正式版：NSH 组件库 0.2.0 / ELY-NSH-Shadcn-Components v0.2.0: first official release.
2. 320 个主组件，Rust 核心实现 / 320 primary components, imported from "ely/shadcn".
3. 另附 40 个别名，也可直接用主组件变体 / Plus 40 aliases in ely/aliases.tsx, or pass a variant prop.
4. 24 套主题，均含浅色与深色模式 / 24 shadcn themes, each with light and dark modes.
5. 配置与导入示例，完整步骤见 README / Part of setup: nsh.json and import; full steps in README.
6. 修复：禁用控件不再挡住相邻控件点击 / Fix: disabled controls no longer block adjacent clicks.
7. 访问网站与在线画廊，看示例与 props / Browse examples and props at elynsh-shadcn.elydora.com.
8. ely-nsh-shadcn v0.2.0 · elynsh-shadcn.elydora.com · MIT（中英同一行）

## 成片

`index.html` 是 HyperFrames 0.10.40 的合成，`npx hyperframes render --fps 60 --quality delivery` 渲染；截图、字体与配乐不进仓库。画面：第 2 场是 320 个主组件各自的截图，第 3、5、7 场是画廊与网站的真实页面，第 6 场是单独打包的小应用，链接紧挨着禁用的复选框，真点两次。配乐是为这一支单独做的：Suno v6.1，“One Spectrum”，80 BPM，纯音乐，曲子编号 6aba5c9e-f479-4fab-abfe-95f1d95d9b0f，由维护者的 Suno Premier 账号生成；开头裁去 0.17 秒，使小节线落在 0、3、6……秒，加响度母带。各场都在小节线上切换，24 套主题按十六分音符换。
