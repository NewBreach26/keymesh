# Google Stitch 使用与提示词包（直接复制使用）

## 使用步骤（30 秒上手）
1. 打开 [Google Stitch](https://stitch.withgoogle.com/)，新建项目（例如命名为 `KeyMesh`）。
2. **先导入设计系统**：在 Stitch 项目设置中导入同目录下的 `DESIGN.md`（`Design System → Import DESIGN.md`），锁定极简暗色、1px 细边框、极低内存原生风视觉体系。
3. **逐页生成**：
   - 桌面端页面：在 Stitch 画布选择 **Web / Desktop** 模式，逐条粘贴下面的 **桌面端 Prompt（D1 ~ D6）**。
   - 手机端页面：切换至 **Mobile** 模式，逐条粘贴 **手机端 Prompt（M1 ~ M5）**。
4. 如需浅色版，在生成完主界面后直接追加一句：`Create a Light Mode variant of this screen using the light theme tokens from DESIGN.md.`

---

## 一、桌面端页面 Prompts（Desktop / Web 模式）

### D1. 主工作台：链接与账号密码保险库（核心主页）
> 复制下方代码块投入 Stitch：

```text
Design a desktop privacy workstation app (1280x800) in Simplified Chinese, following DESIGN.md strictly (flat dark native Rust egui style, crisp 1px borders, no frosted glass or heavy shadows).

Layout — 4-column desktop master-detail architecture:
1. Far-left icon rail (60px wide, #11161E):
   - Top app shield-node logo.
   - 4 vertical nav icons with tooltips: "保险库" (active with blue left indicator), "通讯" (with small unread badge "2"), "设备", "设置".
   - Bottom pinned: green Tox P2P online status dot ("P2P") and a "锁定" padlock button.
2. Category sidebar (180px wide, #11161E):
   - Quick filters: "全部记录 (48)", "置顶收藏 (6)", "最近打开".
   - Tags section: "云服务器", "开发平台", "财务银行", "内网系统", "个人常用" with subtle color dots.
3. Vault list column (360px wide, #0D1117):
   - Top search bar ("搜索名称、链接、账号、标签..." with shortcut hint "Ctrl+K") + primary blue "+ 新建" button.
   - Scrollable compact list of 7 realistic records (each row shows a 32px solid-color initial badge, title, monospace URL, username, star icon, and hover quick action icons for Open Link, Copy Username, Copy Password):
     - "生产环境阿里云控制台" | ecs.console.aliyun.com | ops_admin (SELECTED)
     - "GitHub 主账号" | github.com | dev_lin
     - "公司内部 GitLab" | git.internal.corp | lin.wei
     - "Cloudflare DNS 管理" | dash.cloudflare.com | admin@domain.io
     - "家庭 NAS 管理后台" | 192.168.1.100:5000 | home_root
     - "OpenAI API 控制台" | platform.openai.com | billing@studio.dev
     - "测试环境数据库面板" | db-staging.internal:8080 | readonly_qa
4. Right detail panel (flex-1, #161C26):
   - Header: 40px badge + "生产环境阿里云控制台" + star icon + top-right action buttons: "通过 Tox 分享", "编辑", "删除".
   - Primary CTA bar: prominent blue "一键打开链接" button next to monospace URL "https://ecs.console.aliyun.com".
   - Structured key-value fields inside subtle bordered cards:
     - "账号": "ops_admin" + "复制" button
     - "密码": "••••••••••••••••" + Eye toggle button + "复制" button
     - "标签": pills "云服务器", "生产环境"
     - "扩展字段": "SSH 端口: 22022", "区域: cn-hangzhou"
     - "备注": "仅限办公网 VPN 访问，每月轮换一次密码。"
   - Footer metadata: "本地 AES-256-GCM 加密 · 更新于 10 分钟前".
5. Bottom-right floating toast notification:
   - Compact dark bordered pill: green check icon + "已复制密码 · 18s 后自动清空剪贴板" + clickable link "立即清空".
```

---

### D2. 全局悬浮快启搜索框（Quick Launcher — 桌面端核心亮点）
> 复制下方代码块投入 Stitch：

```text
Design a borderless floating desktop Quick Launcher command palette (620px wide modal floating centered over a subtly dimmed desktop workspace background) in Simplified Chinese, following DESIGN.md (inspired by Raycast / Everything, crisp 1px #344155 border, 12px radius, dark #161C26 surface, zero glassmorphism).

Structure from top to bottom:
1. Search Input Header (52px height, bottom 1px border):
   - Left magnifying glass icon, active text cursor showing typed query "ali", right keyboard pill "ESC".
2. Filtered Result List (5 compact rows, 56px height each):
   - Row 1 (ACTIVE / SELECTED, #232D3D background with 2px blue left bar):
     - Left: 32px teal badge "阿" + title "生产环境阿里云控制台" + muted monospace URL "ecs.console.aliyun.com" & username "ops_admin".
     - Right: 3 crisp inline action buttons with shortcut pills: blue "打开 ↵", subtle "账号 Ctrl+U", subtle "密码 Ctrl+C".
   - Row 2: "阿里云 OSS 对象存储" | oss.console.aliyun.com | storage_bot
   - Row 3: "AliExpress 商家后台" | seller.aliexpress.com | store_cn
   - Row 4: "阿里云测试服务器 SSH" | ssh://root@47.98.12.34:22022 | root
   - Row 5: "Alipay 企业商户平台" | b.alipay.com | finance@corp.cn
3. Bottom Status & Shortcut Hint Bar (34px height, #11161E):
   - Left micro hints: "↑↓ 选择 · ↵ 打开链接 · Ctrl+U 复制账号 · Ctrl+C 复制密码"
   - Right micro actions: "+ 新建记录" | "打开主窗口"
```

---

### D3. Tox 加密通讯与文件传输（含保险库凭证分享卡片）
> 复制下方代码块投入 Stitch：

```text
Design the Tox P2P Encrypted Messenger screen inside the same 1280x800 desktop app frame in Simplified Chinese, following DESIGN.md strictly.

Layout:
1. Far-left icon rail (60px): "通讯" icon active with blue indicator.
2. Friends & Status sidebar (280px wide, #11161E):
   - Top self-status bar: user avatar "林", name "林工", green status "在线 · Tox DHT", and QR code icon button ("我的 Tox ID").
   - Search friends input + "+ 添加好友" icon button + "好友请求 (1)" subtle highlight banner.
   - Friend list (5 contacts with solid initial avatars, green/yellow/gray status dots, last message preview, time, unread badge):
     - "陈明 (运维)" | online | "[加密凭证] 测试环境数据库" | 14:22 (SELECTED)
     - "王芳" | online | "备份包发你了，收一下" | 11:05 | unread "2"
     - "Alex (前端)" | away | "语音通话 08:24" | 昨天
     - "家里 MacBook" | online (device tag "自有设备") | "保险库已同步" | 09:30
     - "赵雷" | offline | "好的收到" | 周一
3. Main Chat Area (flex-1, #0D1117):
   - Chat header (56px, #161C26): "陈明 (运维)" + green dot "在线" + green pill badge "Tox E2E 加密"; right action icons: green-accent "语音通话" phone button, "文件记录" folder icon, "好友详情" info icon.
   - Message stream showing 4 distinct message types cleanly spaced:
     a) Incoming text bubble (#161C26, 1px border): "刚把测试库权限开好了，连不通随时语音叫我。" (14:20)
     b) Outgoing text bubble (#1D3A6E, subtle blue border): "收到，我把最新的部署文档和内网入口发你。" (14:21 ✓✓)
     c) Outgoing P2P File Transfer Card (290px wide, #161C26, 1px border): file icon + "deploy_guide_v2.4.pdf" + "14.8 MB · P2P 直连 4.2 MB/s" + thin blue progress bar at 68% + "暂停" / "取消" micro buttons.
     d) Incoming Shared Vault Credential Card (300px wide, #161C26, subtle green left accent): header with padlock "加密凭证分享" + title "测试环境数据库面板" + monospace URL "https://db-staging.internal:8080" + username "readonly_qa" + masked password "••••••••••••" + two bottom buttons: "一键打开链接" and blue "存入我的保险库".
     e) Centered subtle system pill: "语音通话 · 时长 05:12".
   - Bottom composer (#161C26, top 1px border):
     - Toolbar icons: "发送文件 (支持拖拽)", "分享保险库记录 (钥匙图标)", "表情".
     - Multi-line text input ("输入加密消息，Enter 发送，Shift+Enter 换行...") + blue "发送" button.
```

---

### D4. WebRTC 无服务器语音通话（主通话视图 + 最小化悬浮通话条）
> 复制下方代码块投入 Stitch：

```text
Design the Serverless WebRTC Voice Call experience inside the 1280x800 desktop app in Simplified Chinese, following DESIGN.md strictly.

Show TWO coordinated states clearly in the composition:
1. Main View — Active Voice Call Screen (centered cleanly inside the right workspace pane, #0D1117 canvas with a refined centered #161C26 card 440px wide, 1px #242D3B border):
   - Top status row: green security badge "E2E · WebRTC P2P 直连" + latency pill "24 ms" + top-right "最小化" icon button.
   - Center focal area: large 84px solid teal circular avatar "陈" with subtle static concentric thin ring, contact name "陈明 (运维)", status "加密语音通话中", crisp monospace timer "00:08:24", and a minimal 5-bar static audio level meter.
   - Bottom circular control bar (4 controls with small labels beneath):
     - "静音" (mic icon, dark surface button)
     - "音频设备" (speaker/mic selector dropdown button showing "默认麦克风")
     - "最小化" (collapse icon, lets user return to Vault while talking)
     - "挂断" (red #EF4444 circular button with hangup icon)
2. Top-Right Overlay Preview — Incoming Call Toast Card (320px wide floating card with 1px #344155 border, representing how a call appears when user is in another tab):
   - Avatar "王", name "王芳", subtitle "Tox 加密语音来电 · WebRTC", green "接听" button and red "拒接" button.
3. Also show at the top of the workspace a compact 36px Minimized Floating Call Pill example: "[green dot] 与 陈明 通话中 08:24" with micro buttons "静音", "展开", and red "挂断".
```

---

### D5. 多端设备管理与无服务器 P2P 扫码同步（Device Mesh）
> 复制下方代码块投入 Stitch：

```text
Design the Multi-Device Mesh Sync management screen (1280x800 desktop app) in Simplified Chinese, following DESIGN.md strictly.

Layout:
1. Far-left icon rail (60px): "设备" icon active.
2. Main content area (centered max-width 860px, #0D1117 canvas):
   - Header: title "我的多端设备 (无服务器 P2P 同步)" + subtitle "设备间通过 Tox 端到端加密直连同步，不经过任何中心服务器" + primary blue "+ 配对新设备" button.
   - Current Device Summary Card (#161C26, 1px border):
     - Windows icon + "当前设备：公司 Windows 工作站" (editable pencil icon) + green status pill "已连接 Tox DHT · 自动同步已开启" + button "立即全量同步".
   - Paired Devices List (3 clean cards with OS icons, online status dot, last synced time, and "解绑" button):
     - macOS laptop icon + "个人 MacBook Pro" | green "在线 · 已同步" | "最后同步：刚刚"
     - Linux terminal/desktop icon + "家里 Ubuntu 主机" | gray "离线" | "最后同步：昨天 22:15"
     - Mobile phone icon + "Pixel 9 (Android)" | green "在线 · 正在同步 48 条记录..." | thin green progress indicator
   - Right-side or Modal Card Preview — "配对新设备" Dialog (360px wide, #161C26, 1px #344155 border):
     - Clear crisp black-on-white QR code block (180x180px) centered.
     - Instruction steps: "1. 在手机或其他电脑打开 KeyMesh  2. 扫描此二维码  3. 输入相同主密码完成验证".
     - Monospace pairing code box + countdown "有效期剩余 02:45" + "刷新二维码" button.
```

---

### D6. 主密码锁屏 & 系统安全设置页（可分两次生成）

#### D6a. 主密码解锁屏（Lock Screen）
```text
Design a minimalist, high-trust desktop Lock Screen (1280x800) in Simplified Chinese, following DESIGN.md strictly (deep obsidian #0D1117 background, zero decorative bloat).

Center card (380px wide, #161C26, 12px radius, 1px #242D3B border, 28px padding):
- Top: crisp geometric shield-and-key logo icon + title "KeyMesh" + muted badge "本地 AES-256-GCM 加密 · 无服务器".
- Main input: label "主密码", dark input field (#0F141C, focused blue ring) with masked dots, right eye toggle icon.
- Primary full-width blue button: "解锁保险库 (Enter)".
- Subtle info line below: "忘记主密码无法找回 · 所有密钥仅存于本机".
- Bottom secondary subtle row: "切换数据文件" | "恢复加密备份".
- Small bottom-left status indicator on canvas: "Tox 后台待机中（锁屏不显示消息内容）".
```

#### D6b. 系统与安全设置页（Settings）
```text
Design the Settings screen (1280x800 desktop app) in Simplified Chinese, following DESIGN.md strictly.

Layout:
1. Far-left icon rail (60px): "设置" active.
2. Settings sub-navigation sidebar (200px wide, #11161E):
   - "安全与隐私" (active)
   - "快捷与外观"
   - "Tox 网络与语音"
   - "数据与备份"
   - "关于与开源协议"
3. Settings content area (max-width 680px, cleanly grouped #161C26 cards with 1px borders):
   - Card 1 — 安全策略:
     - "修改主密码" row with button "修改"
     - "自动锁定超时" dropdown ("15 分钟无操作")
     - "系统锁屏时立即锁定" toggle switch (ON)
     - "剪贴板密码自动清空" dropdown ("20 秒后清空")
   - Card 2 — 快捷与系统:
     - "全局快启呼出快捷键" key recorder pill ("Alt + Space" / macOS "⌥ + Space")
     - "外观主题" segmented control ("深色" selected | "浅色" | "跟随系统")
     - "关闭窗口时最小化到托盘 (释放界面内存)" toggle switch (ON)
     - "开机自启动" toggle switch (ON)
   - Card 3 — Tox 与 WebRTC 网络摘要:
     - "我的 Tox ID" monospace truncated box + "复制" + "显示二维码" buttons
     - "联网模式" toggle: "启用 Tox P2P 网络" (ON) with note "关闭后进入纯本地零外联离线模式"
     - "语音输入/输出设备" & collapsible "高级 STUN / TURN 设置" link.
```

---

## 二、手机端页面 Prompts（Mobile 模式 · 390×844）

### M1. 手机端：保险库首页（Vault List）
```text
Design a sleek mobile privacy vault home screen (390x844) in Simplified Chinese, following DESIGN.md strictly (dark #0D1117 background, #161C26 cards, 1px #242D3B borders, thumb-friendly).

Structure from top to bottom:
1. Top header: title "保险库", right status pill (green dot "P2P 已同步") and quick "锁定" padlock icon.
2. Search bar (#0F141C, 42px height): "搜索链接、账号、标签..."
3. Horizontal scrollable filter chips: "全部" (blue active), "置顶", "云服务器", "开发平台", "财务", "内网".
4. Vertical list of 5 vault cards (12px radius, 14px padding, 10px gap):
   - Each card has: 36px solid initial avatar, bold title, monospace URL, username, and a compact bottom/right quick-action bar with 3 clear touch targets: "打开链接", "复制账号", "复制密码".
   - Realistic items: "生产环境阿里云控制台", "GitHub 主账号", "公司内部 GitLab", "Cloudflare DNS", "家庭 NAS 后台".
5. Floating action button (bottom-right above tab bar): blue circular "+" button.
6. Compact toast banner above tab bar: green check + "已复制密码 · 18s 后清空" + "立即清空".
7. Fixed 4-tab bottom navigation bar (#11161E, top 1px border): "保险库" (active), "通讯" (badge 2), "设备", "设置".
```

---

### M2. 手机端：记录详情与随机密码生成器（Vault Detail）
```text
Design a mobile Vault Record Detail & Edit screen (390x844) in Simplified Chinese, following DESIGN.md strictly.

Structure:
1. Top app bar: back arrow, title "记录详情", right actions: star icon, "Tox 分享" icon, "编辑" button.
2. Header summary card (#161C26): 44px badge "阿", "生产环境阿里云控制台", tags "云服务器", "生产环境", and full-width primary blue button "在浏览器中打开链接".
3. Credential fields card (#161C26, 1px border, clear row dividers):
   - "链接": monospace "https://ecs.console.aliyun.com" + copy icon
   - "账号": "ops_admin" + "复制" pill button
   - "密码": "••••••••••••••••" + Eye toggle + "复制" pill button
   - "扩展字段": "SSH 端口: 22022"
   - "备注": "仅限办公网 VPN 访问，每月轮换一次密码。"
4. Bottom sheet preview (partially raised modal card showing "随机密码生成器"):
   - Monospace generated password "K9#mP2!vX8@qL4zR" with strength bar "极强".
   - Length slider (16 位) + 4 compact toggles ("A-Z", "a-z", "0-9", "!@#") + "重新生成" & blue "使用此密码" buttons.
```

---

### M3. 手机端：Tox 加密聊天（含文件与凭证卡片）
```text
Design a mobile Tox P2P Encrypted Chat conversation screen (390x844) in Simplified Chinese, following DESIGN.md strictly.

Structure:
1. Top app bar (#11161E, bottom 1px border): back arrow, avatar "陈", name "陈明 (运维)" with subtitle green dot "在线 · Tox E2E", right green-accent phone icon (WebRTC voice call) and overflow menu.
2. Scrollable chat stream (#0D1117):
   - Incoming bubble (#161C26): "测试库账号发你了，手机上也能直接存进保险库。"
   - Incoming Shared Credential Card (full-width inside bubble, #161C26, green left border): padlock header "加密凭证分享", title "测试环境数据库面板", monospace URL "db-staging.internal:8080", username "readonly_qa", masked password, and two clear touch buttons: "打开链接" | blue "存入保险库".
   - Outgoing P2P File Transfer Card (#1D3A6E): "deploy_guide_v2.4.pdf · 14.8 MB", thin progress bar 100% + "P2P 已送达".
   - Centered call log chip: "加密语音通话 05:12".
3. Bottom input bar (#11161E, safe-area padding):
   - Left "+" button (expandable tray for "发送文件" and "分享保险库记录"), rounded input field ("发送端到端加密消息..."), right blue send icon button.
```

---

### M4. 手机端：WebRTC 加密语音通话（Voice Call）
```text
Design a full-screen mobile WebRTC Voice Call screen (390x844) in Simplified Chinese, following DESIGN.md strictly (clean dark obsidian #0D1117, high contrast, zero clutter).

Structure:
1. Top bar: left collapse/minimize chevron icon, center green pill badge "E2E · WebRTC P2P 直连".
2. Upper-middle focal area:
   - Large 104px circular solid teal avatar "陈" with subtle thin static concentric ring.
   - Contact name "陈明 (运维)" (22px semibold).
   - Monospace call timer "00:08:24" and subtle 5-bar voice level indicator.
   - Muted status note: "Tox 信令已加密 · 延迟 24ms".
3. Lower control grid (clean 3-button row + large centered red hang-up button):
   - Row of 3 circular 60px dark surface buttons (#161C26, 1px border) with labels: "静音", "扬声器", "切回聊天".
   - Centered below: 68px circular red (#EF4444) hang-up button with white phone-down icon.
```

---

### M5. 手机端：扫码配对设备 & 锁屏解锁
```text
Design a mobile Multi-Device QR Pairing & Sync screen (390x844) in Simplified Chinese, following DESIGN.md strictly.

Structure:
1. Top app bar: title "我的设备", right blue "+ 扫码配对" button.
2. Sync status banner (#161C26, 1px border): green Tox DHT dot + "无服务器 P2P 同步已启用 · 48 条记录已同步".
3. Device list cards (3 items with OS icons, status dot, last sync time):
   - "当前设备：Pixel 9 (Android)" (this device badge)
   - "公司 Windows 工作站" | green "在线 · 刚刚同步"
   - "个人 MacBook Pro" | gray "离线 · 2 小时前"
4. Inline interactive card at bottom ("配对其他设备"):
   - Two clean side-by-side action cards:
     - Left: QR Scanner icon + "扫描电脑二维码" (primary blue accent)
     - Right: QR Code icon + "显示本机二维码"
   - Security note: "配对需验证同一主密码，数据仅在自有设备间点对点加密传输。"
5. Fixed 4-tab bottom navigation bar with "设备" active.
```
