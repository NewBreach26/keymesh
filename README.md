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

## 项目文档 / Documentation

当前仓库处于产品设计与 UI 规范阶段，所有设计交接文档均位于 `docs/` 目录：

| 文档 | 说明 |
| :--- | :--- |
| [产品需求文档（UI 设计交接版）](docs/产品需求文档_UI设计交接版.md) | 完整产品定位、信息架构、桌面/移动端页面清单、交互细节与极低内存视觉约束 |
| [DESIGN.md](docs/DESIGN.md) | 原生 Rust (`egui`) 设计系统规范（暗色/浅色配色 Token、字体、圆角、组件规范） |
| [STITCH_PROMPTS.md](docs/STITCH_PROMPTS.md) | 面向 Google Stitch 的桌面端（D1~D6）与移动端（M1~M5）高保真 UI 生成提示词包 |

---

## 仓库目录规划 / Repository Layout

```text
keymesh/
├── docs/                           # 产品需求、设计系统与 UI 原型提示词
│   ├── 产品需求文档_UI设计交接版.md
│   ├── DESIGN.md
│   └── STITCH_PROMPTS.md
├── LICENSE                         # GNU General Public License v3.0
└── README.md
```

---

## 开源协议 / License

本项目基于 [GNU General Public License v3.0 (GPL-3.0)](LICENSE) 协议开源。
