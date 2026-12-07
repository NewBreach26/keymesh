# KeyMesh

> **Open-source, serverless, ultra-lightweight privacy workbench built with Rust**: local encrypted link & password vault, Tox P2P encrypted chat & file transfer, WebRTC voice calls, and serverless multi-device sync.
>
> **开源、无中心服务器、极低内存占用、本地加密优先** 的全平台个人隐私与效率工作台，集 **「链接与账号密码快启保险库」+「Tox 端到端加密通讯/文件传输」+「WebRTC 点对点语音通话」+「多端无服务器 P2P 同步」** 于一体。

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)

---

## 核心特性 / Key Features

- **极速悬浮快启保险库（Quick Launcher & Vault）**：桌面端全局快捷键一键呼出（Win/Linux `Alt+Space`、macOS `⌥+Space`），1~3 秒内完成模糊搜索、打开链接、复制账号与密码（支持剪贴板自动清空倒计时）。
- **纯本地端到端加密（Local-First & Zero-Server）**：无中心服务器、无云端托管；支持纯本地离线模式与绿色便携存储。
- **Tox P2P 加密通讯与文件传输**：基于去中心化 Tox 网络实现端到端加密文字消息、P2P 文件直传，以及保险库加密凭证一键安全分享。
- **WebRTC 无服务器语音通话**：使用 Tox 加密通道传递信令，WebRTC 建立点对点加密语音通话，支持桌面端最小化悬浮通话条。
- **多端设备网格同步（Device Mesh）**：覆盖 **Windows / macOS / Linux** 桌面端与 **Android / iOS** 移动端，通过二维码 + 主密码验证完成设备间点对点加密同步。
- **原生极轻内存占用**：桌面端采用 **Rust + `egui`**，拒绝重型 Electron / WebView 封装，追求极致启动速度与后台低内存常驻。

---

## 高保真 UI 原型预览 / Interactive UI Prototypes (28 Screens)

全套 **桌面端 + 手机端（深色/浅色双主题）** 高保真 HTML 原型与设计规范已就绪：

- **在线交互预览（GitHub Pages）**：👉 **[点击打开在线 UI 原型总览 (https://newbreach26.github.io/keymesh/)](https://newbreach26.github.io/keymesh/)**  
  *（首次需在仓库 `Settings → Pages → Branch` 选择 `main` + `/docs` 并点击 `Save` 开启；注意：在 GitHub 代码列表里直接点 `.html` 文件只会显示源码，请通过上方 Pages 链接或本地浏览器打开。）*
- **本地一键浏览**：克隆或下载后，直接在电脑资源管理器用浏览器打开 `docs/index.html` 即可切换全部 **28 个页面**（支持深/浅色一键对照、桌面 `1280×800` 与手机 `390×844` 视口切换）。

### 页面索引

| 模块 | 桌面端（深色 / 浅色） | 手机端（深色 / 浅色） |
| :--- | :--- | :--- |
| **链接与账号密码保险库** | [深色](docs/stitch_design_system_implementation/keymesh_d1/code.html) / [浅色](docs/stitch_design_system_implementation/keymesh_light/code.html) | [深色](docs/stitch_design_system_implementation/m1/code.html) / [浅色](docs/stitch_design_system_implementation/light_1/code.html) |
| **全局快启搜索框 / 记录详情与密码生成** | [深色](docs/stitch_design_system_implementation/quick_launcher/code.html) / [浅色](docs/stitch_design_system_implementation/light_6/code.html) | [深色](docs/stitch_design_system_implementation/m2/code.html) / [浅色](docs/stitch_design_system_implementation/light_4/code.html) |
| **Tox 加密通讯与文件传输** | [深色](docs/stitch_design_system_implementation/tox/code.html) / [浅色](docs/stitch_design_system_implementation/tox_light_1/code.html) | [深色](docs/stitch_design_system_implementation/tox_m3/code.html) / [浅色](docs/stitch_design_system_implementation/tox_light_2/code.html) |
| **WebRTC 无服务器语音通话** | [深色](docs/stitch_design_system_implementation/webrtc_d4/code.html) / [浅色](docs/stitch_design_system_implementation/webrtc_light_2/code.html) | [深色](docs/stitch_design_system_implementation/webrtc_m4/code.html) / [浅色](docs/stitch_design_system_implementation/webrtc_light_1/code.html) |
| **多端设备管理与 P2P 扫码同步** | [深色](docs/stitch_design_system_implementation/p2p_d5/code.html) / [浅色](docs/stitch_design_system_implementation/p2p_light/code.html) | [深色](docs/stitch_design_system_implementation/m5/code.html) / [浅色](docs/stitch_design_system_implementation/light_5/code.html) |
| **主密码解锁屏** | [深色](docs/stitch_design_system_implementation/d6a/code.html) / [浅色](docs/stitch_design_system_implementation/light_3/code.html) | — |
| **系统与安全设置** | [深色](docs/stitch_design_system_implementation/d6b/code.html) / [浅色](docs/stitch_design_system_implementation/light_2/code.html) | — |
| **系统托盘、来电横条与悬浮通话小窗** | [托盘待机与来电横条](docs/stitch_design_system_implementation/_1/code.html) · [托盘右键菜单与悬浮窗](docs/stitch_design_system_implementation/_2/code.html) | — |
| **设计系统与组件规范看板** | [色彩系统与基础组件](docs/stitch_design_system_implementation/keymesh_d2/code.html) · [按钮与表单组件库](docs/stitch_design_system_implementation/keymesh_d3/code.html) | — |

---

## 项目文档 / Documentation

| 文档 | 说明 |
| :--- | :--- |
| [产品需求文档（UI 设计交接版）](docs/产品需求文档_UI设计交接版.md) | 完整产品定位、信息架构、桌面/移动端页面清单、交互细节与极低内存视觉约束 |
| [DESIGN.md](docs/DESIGN.md) | 原生 Rust (`egui`) 设计系统规范（暗色/浅色配色 Token、字体、圆角、组件规范） |
| [keymesh_design_system.md](docs/stitch_design_system_implementation/keymesh_design_system.md) | Stitch 扩展设计 Token 规范（完整双主题色板、排版阶梯、动效时长与组件映射） |
| [STITCH_PROMPTS.md](docs/STITCH_PROMPTS.md) | 面向 Google Stitch 的桌面端（D1~D6）与移动端（M1~M5）高保真 UI 生成提示词包 |

---

## 仓库目录规划 / Repository Layout

```text
keymesh/
├── docs/
│   ├── index.html                           # 28 套 UI 原型交互式总览预览页（支持 GitHub Pages）
│   ├── 产品需求文档_UI设计交接版.md            # 产品需求与全平台交互规范
│   ├── DESIGN.md                            # 原生 Rust egui 视觉与低内存设计约束
│   ├── STITCH_PROMPTS.md                    # Stitch 页面生成提示词
│   └── stitch_design_system_implementation/ # 28 套深浅色高保真 HTML 原型与扩展设计系统
├── LICENSE                                  # GNU General Public License v3.0
└── README.md
```

---

## 开源协议 / License

本项目基于 [GNU General Public License v3.0 (GPL-3.0)](LICENSE) 协议开源。
