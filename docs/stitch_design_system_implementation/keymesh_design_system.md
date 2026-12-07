---
name: KeyMesh Native Privacy Workstation
description: "Local-first, serverless, ultra-low-memory cross-platform privacy workstation design system with crisp 1px borders and tonal dark/light surfaces."
version: 1.0.0
platforms:
  - windows
  - macos
  - linux
  - mobile
theme: dark-default
---

# DESIGN.md — KeyMesh (开源无服务器隐私工作台)

## 1. Visual Overview & Aesthetic Philosophy
KeyMesh is a **local-first, serverless, ultra-low-memory** cross-platform privacy workstation (Windows / macOS / Linux desktop built with Rust + `egui`, plus Mobile companion). It unites:
1. **Quick-Launch Link & Password Vault** (instant search, 1-click open URL, 1-click copy username/password with clipboard auto-clear)
2. **Tox P2P Encrypted Messenger & File Transfer** (friends, E2E text chat, P2P file cards, shared credential cards)
3. **Serverless WebRTC Voice Calling** (Tox P2P signaling + WebRTC voice media)
4. **Device Mesh Sync** (serverless multi-device QR pairing across PC & Mobile)

The visual direction blends the **crisp speed of Raycast / Linear** with the **calm trustworthiness of a security vault**:
- Deep slate/obsidian dark surfaces by default (with a clean light theme variant).
- High information clarity without clutter; keyboard-first efficiency on desktop, thumb-friendly ergonomics on mobile.
- Simplified Chinese (`简体中文`) UI labels with crisp monospace formatting for URLs, credentials, keyboard shortcuts, Tox IDs, and call timers.

## 2. Native Rust (`egui`) & Ultra-Low Memory Design Rules
Because this application targets **minimal RAM usage and near-zero idle CPU**, all UI screens MUST follow strict native-friendly rules:

### DO
- **Use tonal surface steps + `1px solid` hairline borders** (`#242D3B`) to define cards, panels, and separators.
- **Use system native sans-serif typography** for Chinese/Latin UI copy and **monospace** for URLs, masked passwords, Tox IDs, file sizes, and countdown timers.
- **Use uniform 1.5px-stroke monochrome vector icons** (Lucide / Feather style).
- **Use solid-color circular initial avatars** (muted indigo, teal, amber, slate) when a site or contact has no custom image.
- **Keep lists regular and scannable** (consistent row heights, crisp alignment) to support virtualized scrolling across thousands of vault records.
- **Show clear security indicators**: E2E padlock badge (`#10B981`), masked password dots (`••••••••••••`), clipboard auto-clear countdown banner, and explicit offline/P2P connection status dots.

### DON'T
- **NO heavy frosted glass / backdrop-blur / glassmorphism** overlays.
- **NO large decorative drop shadows** (use only subtle `0 8px 24px rgba(0,0,0,0.45)` on floating modals like the Quick Launcher or incoming call toast).
- **NO background photos, noisy textures, glowing neon gradients, or ambient loop animations**.
- **NO oversized marketing hero illustrations** inside productivity views.

## 3. Color Semantics
- **Canvas (`#0D1117`) & Sidebar (`#11161E`)**: Base workspace chrome.
- **Surface (`#161C26`) & Hover (`#1E2633`)**: Cards, list items, detail panels, chat bubbles (incoming).
- **Primary Action (`#3B82F6`)**: Primary buttons ("新建记录", "打开链接", "发送"), active tab indicator, focused input ring, outgoing chat bubbles (tinted `#1D3A6E` with `#3B82F6` border or `#2563EB` fill).
- **Security / Encrypted / Online (`#10B981`)**: E2E encryption badges, Tox DHT connected dot, WebRTC P2P active voice badge, "Accept Call" button.
- **Warning / Connecting (`#F59E0B`)**: Tox connecting/away status, clipboard auto-clear countdown accent, offline sync pending notice.
- **Danger / Destructive (`#EF4444`)**: Hang up / reject call, delete record, lock error state.

```yaml
colors:
  bg_canvas: "#0D1117"
  bg_sidebar: "#11161E"
  bg_surface: "#161C26"
  bg_surface_hover: "#1E2633"
  bg_surface_active: "#232D3D"
  bg_input: "#0F141C"
  border_subtle: "#242D3B"
  border_strong: "#344155"
  text_primary: "#EDF2F7"
  text_secondary: "#94A3B8"
  text_muted: "#64748B"
  accent_primary: "#3B82F6"
  accent_primary_hover: "#2563EB"
  accent_security: "#10B981"
  accent_warning: "#F59E0B"
  accent_danger: "#EF4444"
  light_bg_canvas: "#F6F8FA"
  light_bg_sidebar: "#EEF2F6"
  light_bg_surface: "#FFFFFF"
  light_bg_surface_hover: "#F1F5F9"
  light_border_subtle: "#DCE3EC"
  light_text_primary: "#0F172A"
  light_text_secondary: "#475569"
  light_text_muted: "#94A3B8"
  primary: "#3B82F6"
  on-primary: "#1E1E1E"
  primary-hover: "#2563EB"
  secondary: "#10B981"
  on-secondary: "#393939"
  warning: "#F59E0B"
  on-warning: "#0F172A"
  danger: "#EF4444"
  on-danger: "#1C1C1C"
  outgoing-bubble: "#1D3A6E"
  dark:
    canvas: "#0D1117"
    sidebar: "#11161E"
    surface: "#161C26"
    surface-hover: "#1E2633"
    surface-active: "#232D3D"
    input: "#0F141C"
    border-subtle: "#242D3B"
    border-strong: "#344155"
    on-surface: "#EDF2F7"
    on-surface-secondary: "#94A3B8"
    on-surface-muted: "#64748B"
  light:
    canvas: "#F6F8FA"
    sidebar: "#EEF2F6"
    surface: "#FFFFFF"
    surface-hover: "#F1F5F9"
    surface-active: "#E2E8F0"
    input: "#FFFFFF"
    border-subtle: "#DCE3EC"
    border-strong: "#CBD5E1"
    on-surface: "#0F172A"
    on-surface-secondary: "#475569"
    on-surface-muted: "#64748B"
```

## Typography

In browser previews, **Inter** (paired with system CJK sans-serif fallbacks for Simplified Chinese) and **JetBrains Mono** render the UI hierarchy and technical credentials.

Icons: Lucide

```yaml
typography:
  display-lg:
    fontFamily: "Inter"
    fontSize: 22px
    fontWeight: 600
    lineHeight: 28px
    letterSpacing: -0.25px
  page-title:
    fontFamily: "Inter"
    fontSize: 18px
    fontWeight: 600
    lineHeight: 24px
  section-title:
    fontFamily: "Inter"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 20px
  body-md:
    fontFamily: "Inter"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 20px
  label-lg:
    fontFamily: "Inter"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 18px
  label-sm:
    fontFamily: "Inter"
    fontSize: 11px
    fontWeight: 500
    lineHeight: 16px
  caption:
    fontFamily: "Inter"
    fontSize: 11px
    fontWeight: 400
    lineHeight: 16px
  mono-code:
    fontFamily: "JetBrains Mono"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 18px
  mono-sm:
    fontFamily: "JetBrains Mono"
    fontSize: 11px
    fontWeight: 400
    lineHeight: 16px
```

## Layout & Spacing

Desktop uses a multi-column master-detail architecture anchored by a `60px` left icon rail, while mobile (`390x844`) uses a single-column scrollable layout with a fixed 4-tab bottom bar. All spacing derives from a strict `4px` base unit.

```yaml
spacing:
  unit: 4px
  compact_gap: 8px
  card_padding: 12px
  panel_padding: 16px
  nav_rail_width: 60px
  compact-gap: 8px
  card-padding: 12px
  panel-padding: 16px
  section-gap: 24px
  modal-padding: 28px
  nav-rail-width: 60px
```

## Elevation & Depth

Depth is communicated strictly through tonal surface steps (`#0D1117` canvas → `#11161E` sidebar → `#161C26` surface → `#1E2633` hover) and `1px solid` hairline borders (`#242D3B` subtle, `#344155` strong). Floating modals (Quick Launcher, incoming call toast) may use at most a subtle `0 8px 24px rgba(0,0,0,0.45)` shadow without backdrop blur.

## Shapes

Compact, utilitarian corner radii keep the workstation crisp and native-feeling: `4px` for micro tags/shortcut pills, `6px` for buttons and inputs, `8px` for cards and chat bubbles, `12px` for floating modals and mobile cards, and `9999px` for status pills and circular avatars.

```yaml
rounded:
  xs: 4px
  sm: 6px
  md: 8px
  lg: 12px
  pill: 9999px
  DEFAULT: 8px
  full: 9999px
```

## Motion & Micro-interaction

Interactions are immediate and understated, with zero ambient loop animations. Hover and active state changes settle in `100ms`, and floating overlays enter in `150ms` while honoring `prefers-reduced-motion`.

```yaml
motion:
  state-change:
    duration: 100ms
    delay: 0ms
    timingFunction: ease-out
  surface-enter:
    duration: 150ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
  surface-exit:
    duration: 100ms
    delay: 0ms
    timingFunction: cubic-bezier(0.3, 0, 1, 1)
```

## 4. Core Component Specifications

### Navigation Chrome
- **Desktop**: Fixed left icon rail (`60px` wide) with 4 primary destinations (`保险库`, `通讯`, `设备`, `设置`) + bottom pinned `在线状态点` and `立即锁定` button.
- **Mobile**: Fixed bottom 4-tab bar (`保险库`, `通讯`, `设备`, `设置`) with clean icons and labels, safe-area aware.
- **Cross-OS Window Controls**: Standard desktop framing; keyboard shortcut badges use compact pill tags (`11px` monospace, `#1E2633` bg, `1px solid #344155` border, e.g., `Alt+Space`, `Enter`, `Ctrl+C`).

### Vault List Item & Quick Actions
- Compact row (`56px` height on desktop, `68px` card on mobile).
- Left: `32px` rounded-md initial/site badge.
- Middle: Bold title (`13px`) + truncated monospace URL (`11px`, muted) + username preview.
- Right: Quick icon buttons for **打开链接 (External Link)**, **复制账号 (User Copy)**, and **复制密码 (Key Copy)**.

### Quick Launcher (Desktop Floating Command Palette)
- Borderless centered floating modal (`620px` wide, `12px` radius, `1px solid #344155` border).
- Top: Large single-line search input (`48px` height) with search icon and `ESC` pill.
- Middle: 6 compact result rows; active row highlighted in `#232D3D` with left `2px` `#3B82F6` accent bar and inline shortcut pills (`Enter 打开` / `Ctrl+U 账号` / `Ctrl+C 密码`).
- Footer (`32px` height): Keyboard hints on the left; `+ 新建记录` and `打开主窗口` micro-links on the right.

### Encrypted Chat Bubbles & Special Cards
- **Text Bubble**: Clean `8px` radius, crisp timestamp + delivery status checkmarks.
- **File Transfer Card**: `280px` structured card with file icon, filename, file size, thin `4px` progress bar (`#3B82F6`), transfer speed, and action buttons (`暂停` / `打开文件夹` / `接收`).
- **Shared Vault Credential Card**: Distinct security card with `#10B981` subtle lock header ("加密凭证分享"), title, URL, username, masked password, and bottom action row (`一键打开链接` | `存入我的保险库`).

### WebRTC Voice Call UI
- **Active Call Panel**: Clean dark centered surface with contact avatar, gentle static ring indicator, caller name, monospace timer (`00:08:24`), green badge `E2E · WebRTC P2P`, and circular control buttons (`静音`, `音频设备`, `最小化`, red `挂断`).
- **Desktop Minimized Call Bar**: Compact top/floating pill (`36px` height) showing `[green dot] 与 张三 通话中 08:24` + micro buttons (`静音`, `展开`, red `挂断`) so users can seamlessly check passwords while talking.

### Global Clipboard Security Toast
- Bottom-right (desktop) or bottom-floating (mobile) compact dark pill (`1px solid #344155`):
  - Green check icon + `已复制密码 · 18s 后自动清空剪贴板` + text button `立即清空`.

## Components

Component implementations live as individual HTML sticker sheet files in
`components/`. Each file contains the canonical, styled HTML components with
`<!-- COMPONENT: name -->` comment markers. Read each file before use.

- **Badge** → `@components/badge.html` — `badge-numeric`, `badge-dot`
- **Button** → `@components/button.html` — `button-primary`, `button-icon`, `button-with-icon`
- **Card** → `@components/card.html` — `card-elevated`, `card-action`, `card-interactive`, `card-interactive-2`
- **Input Field** → `@components/input-field.html` — `input-field-text`, `input-field-icon`
- **Typography** → `@components/typography.html` — `typography-display`, `typography-body`, `typography-label`
