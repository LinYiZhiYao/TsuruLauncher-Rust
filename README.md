<div align="center">

# Tsuru Launcher · Rust

**Minecraft 启动器（Rust + Tauri v2 重构版）· 动效优先**

Windows 10+ · Rust · Tauri v2 · iOS 26 Liquid Glass · GPL-3.0

[![Release](https://img.shields.io/github/v/release/LinYiZhiYao/TsuruLauncher-Rust?style=flat-square&label=release)](https://github.com/LinYiZhiYao/TsuruLauncher-Rust/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/LinYiZhiYao/TsuruLauncher-Rust/total?style=flat-square)](https://github.com/LinYiZhiYao/TsuruLauncher-Rust/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2B-0078D4?style=flat-square&logo=windows)](https://github.com/LinYiZhiYao/TsuruLauncher-Rust/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-Tauri%20v2-CE422B?style=flat-square&logo=rust)](https://v2.tauri.app/)
[![License](https://img.shields.io/github/license/LinYiZhiYao/TsuruLauncher-Rust?style=flat-square)](LICENSE)

[![WPF 原版](https://img.shields.io/badge/姊妹仓库-WPF%20%2F%20.NET%208%20版-10B981?style=flat-square&logo=dotnet)](https://github.com/LinYiZhiYao/TsuruLauncher)
[![Rust 版](https://img.shields.io/badge/当前仓库-Rust%20%2B%20Tauri%20v2%20版-CE422B?style=flat-square&logo=rust)](https://github.com/LinYiZhiYao/TsuruLauncher-Rust)

[双版本索引](#双版本同步维护索引) · [下载](#下载) · [界面](#界面) · [设计](#设计) · [从源码构建](#从源码构建) · [版本历史](#版本历史)

</div>

---

## 双版本同步维护索引

**Tsuru Launcher** 采用 **WPF (.NET 8)** 与 **Rust + Tauri v2** 双线同步维护，功能矩阵、iOS 26 液态玻璃美学、动效曲线与 Release 版本号保持完全一致，且两版配置文件互相隔离，可在同一台电脑上放心并存：

| 维度 | [WPF 版 (`TsuruLauncher`)](https://github.com/LinYiZhiYao/TsuruLauncher) | **Rust 版 (`TsuruLauncher-Rust`)（当前仓库）** |
|------|------|------|
| **技术栈** | C# / .NET 8 / WPF / WPF-UI | **Rust + Tauri v2 + 原生 GPU WebView2** |
| **运行依赖** | Windows 10+ & .NET 8 桌面运行时 | **免 .NET 运行时，安装包仅 ~5.4 MB**（复用系统 WebView2） |
| **配置文件** | `%APPDATA%\TsuruLauncher\config.json` | `%APPDATA%\TsuruLauncher\config-rs.json`（独立存储，首次自动平滑迁移） |
| **最新版本** | `v1.2.0` | **`v2.0.4`（Rust 旗舰稳定版）** |
| **适合人群** | 习惯经典原生 WPF 渲染与桌面安装向导 | 追求极致轻量单文件、真 GPU 实时高斯模糊与 120fps 弹簧动效 |

---

## 这是什么

**Tsuru Launcher** 的全量 **Rust + Tauri v2** 原生重写版本。

微软正版 OAuth / 第三方外置登录 (Yggdrasil + `authlib-injector`) / 离线 RFC 4122 账号 + Windows DPAPI 凭据加密、多实例与版本隔离、Fabric / Forge / NeoForge / Quilt / OptiFine 全加载器安装、Modrinth / CurseForge + 国内 MCIM 镜像双源容灾、`.mrpack` 整合包拖放导入导出、Three.js 3D 皮肤实时预览与 Mojang 皮肤上传、实时启动日志 + `mclo.gs` 脱敏分享、实验室 8 大离线工具 + 620 题 NCRE 二级 Python 刷题与模拟考 —— 全部由原生 Rust 后端异步驱动。

与 WPF 版一样，真正下狠功的是**手感与光学质感**：

- **全站 19 点谐振弹簧动效引擎**（`dist/motion.js`）：逐帧移植自原版 `SpringEase.cs`（28 采样点 CSS `linear(...)` 谐振曲线），左栏滑块拉伸、全站分段胶囊 FLIP 滑动、右侧筛选栏 **X+Y 双轴斜向飞跃**、两拍重叠页面转场、弹窗/Toast 真实反向退场、惯性丝滑滚轮，全程无硬切。
- **全自绘 iOS 26 液态玻璃控件**：零原生 Windows `<select>` 下拉框，全部替换为毛玻璃悬浮菜单（视口边缘自动上下翻转 + 弹簧弹出）；主按钮与胶囊采用 2026 高定缎面光学梯度与双层光标镜面追光。

## 界面

**启动预加载页** — 美西螈风格自适应开屏预加载，并行初始化本地实例、Java 运行时、3D 皮肤、官方新闻与热门资源缓存，进主界面即刻零卡顿

![启动预加载页](docs/screenshots/splash.png)

**极简首页（翡玉绿 · 浅色）** — 一体化无缝液态玻璃壳层、2026 缎面光学按钮、真实 64×64 皮肤像素头像、顶栏运行中实时 CPU/RAM 动态胶囊与强杀、一键「帧率体检」、`Ctrl+K` 快捷命令、多服监控与动态轮换每日挑战

![首页](docs/screenshots/home.png)

**帧率体检与硬件智能优化（曜石黑 · 深色）** — 零延迟读取本机 GPU / CPU / 物理内存，对当前实例自动打分（`S/A/B/C` 环形评分），一键修复堆内存、分代 ZGC、`options.txt` 瓶颈，并支持一键批量补齐 Sodium / Lithium / FerriteCore / Entity Culling / ImmediatelyFast（或 Embeddium / ModernFix）黄金优化全家桶

![帧率体检](docs/screenshots/fps-doctor-dark.png)

**游玩热力图与 10 项成就洞察** — 自动记录每次启动的时长、实例占比、峰值内存与崩溃次数，生成近 30 周 GitHub / Apple Fitness 风格热力图、连续打卡天数与 10 项真实数据驱动成就墙

![游玩热力图与成就](docs/screenshots/telemetry.png)

**极简首页（曜石黑 · 深色瓷白）** — Apple / Vercel 级极简单色「曜石黑」预设（浅色缎面黑 / 深色陶瓷白），全站按钮、开关与滑块自动感知对比度

![曜石黑深色主页](docs/screenshots/home-obsidian-dark.png)

**信息主页（网格模式 · 深色）** — 8 大可编辑小组件网格（置顶实例、快捷启动、当前账号、游玩统计、最近世界、新闻、Java、服务器直连），支持半宽/整行切换、撤销与紧凑模式

![信息主页](docs/screenshots/dashboard-dark.png)

**版本设置（美西螈风格 7 栏侧边栏）** — 通用 / 安装 / 内容与 Mod（含冲突体检 + 二分排查 + **材质包 `pack.png` 预览** + 存档 ZIP 备份 + 截图画廊 + **内置 Mod 配置文件编辑器**） / **游戏优化（`options.txt` + Sodium + 超限夜视）** / 游戏窗口 / Java 及内存 / 启动准备（含一键导出独立 `.bat` 启动脚本）七大独立模块

![版本设置](docs/screenshots/version-settings.png)

**资源站 & 一键精选配方中心** — Modrinth / CurseForge + 国内 MCIM 镜像，3 列紧凑卡片 +「热门 / 最新」双精选区块，支持 **0ms LRU 内存缓存**、**`+ 清单` 批量安装购物袋**、**4 套一键精选配方（高帧电竞 / 电影光影 / 生电红石 / 原版 QoL）** 4 线程并行装入、版本自动高亮「✓ 匹配当前实例」、图库灯箱全屏浏览与右侧 18 类别 **X+Y 双轴斜向滑动筛选芯片**

![资源站](docs/screenshots/resources.png)

**一键精选配方中心（曜石黑 · 深色）** — 按当前实例加载器（Fabric/Quilt 或 Forge/NeoForge）自动适配精选模组与光影配方，实时检测已装状态并支持 4 线程并行一键补齐

![一键精选配方中心](docs/screenshots/recipes-dark.png)

**实例库 & 跨启动器一键迁移导入** — 分段胶囊筛选、搜索过滤、一键克隆 / 快捷方式 / 加载器 / 设置 / 启动、全毛玻璃创建实例向导，以及自动发现 Prism Launcher / MultiMC / Modrinth App（或手动选择 PCL2 / HMCL 目录）安全迁移模组、存档（防覆盖自动重命名）、资源包与配置

![实例库](docs/screenshots/download.png)

![跨启动器一键迁移导入](docs/screenshots/importer-dark.png)

**皮肤选择器** — Three.js WebGL 3D 角色实时预览（支持拖动旋转、正背面切换、Slim/Classic 切换、**4 动作模式：呼吸/行走/旋转/定格**、**一键导出透明背景 3D 立绘 PNG**、64×64 PNG 拖放导入、**按正版玩家名一键拉取 3D 皮肤**与正版账号上传同步）

![皮肤选择器](docs/screenshots/skin.png)

**实验室** — 12 大本地离线与联机工具（崩溃日志分析 + AI 脱敏提问包、JVM 参数生成、渐变文字、颜色转换、种子与离线 UUID、文本编码、AI 工具管理器、620 题 NCRE 二级 Python 刷题与 100 分全真模拟考、**纯 Rust NBT 结构浏览器**、**EasyTier 免管理员 P2P 联机房间 + 公益节点并发测速优选**、**实例 Mod 对比与一键同步器**、**主世界↔下界 1:8 坐标/区块换算与像素圆环建筑蓝图生成器**）

![实验室](docs/screenshots/lab.png)

**坐标换算与像素圆环建筑蓝图（曜石黑 · 深色）** — 主世界↔下界 1:8 传送门坐标、Chunk 区块与 `.mca` 区域文件即时换算，内置实时像素圆环/圆盘建筑网格、对称轴线与方块组数统计

![坐标与像素圆环蓝图](docs/screenshots/coords-dark.png)

**EasyTier 免管理员 P2P 联机房间** — 零公网 IP、零 UAC 端口转发，支持公益中继并发 RTT 测速优选 + 主/备双节点容灾、邀请码实时解码预览与局域网世界自动发现/重广播

![P2P 联机房间](docs/screenshots/p2p.png)

**设置** — 浅色 / 深色 / OLED 纯黑三模式、8 组现代珠宝强调色单行排布、GPU 实时背景高斯模糊、液态玻璃通透度调节、镜面追光开关、隐私模式、DPAPI 加密账号导入导出与 **Apple 风格磁盘空间透视镜（Storage Lens）**

![设置](docs/screenshots/settings.png)

**磁盘空间透视镜（Storage Lens · 曜石黑深色）** — 并发剖析 `.minecraft` 下实例/模组/存档、游戏材质与音频、运行库、世界备份、日志崩溃与缓存空间占用，按体积排行各实例，支持一键清理旧日志/崩溃报告与缓存

![磁盘空间透视镜](docs/screenshots/storage-lens-dark.png)

## 设计

### 动效体系（`dist/motion.js`）

- **真实谐振弹簧曲线**：从 WPF `SpringEase.cs` 的阻尼简谐方程（`stiffness / damping / mass`）精确采样 28 点生成 `linear(...)`，分别提供 `SPRING_SNAPPY`、`SPRING_BOUNCY` 与 `AxolotlMotion` 全套贝塞尔缓动。
- **零销毁原地更新**：导航栏滑块、所有分段胶囊、资源站右侧 18 类/环境/版本筛选芯片、iOS 开关、账号抽屉手风琴均在 DOM 原地切换状态并由 WAAPI 驱动 FLIP 滑移，绝不暴力整页重绘打断过渡。
- **双层镜面追光与惯性滚轮**：卡片与主按钮实时追踪光标渲染柔和径向高光与玻璃边缘折射光环；自定义阻尼惯性滚轮让长列表与资源瀑布流顺滑跟手。

### 安全与性能架构（`src-tauri/src/`）

- **单文件极速原生后端**：基于 Rust `tokio` 异步并发引擎与 `reqwest`（Windows 原生 TLS）驱动多路下载、SHA-1 校验、Modrinth/BMCLAPI/MCIM 容灾与游戏进程日志流。
- **Windows DPAPI 凭据加密**：所有正版 / 外置令牌在落盘 `config-rs.json` 与导出账号备份时均经 `CryptProtectData` 加密，启动日志与 `mclo.gs` 上传前自动脱敏 `--accessToken`。
- **隐私模式脱敏**：开启隐私模式后自动隐藏玩家名并脱敏设置/实例目录中的本机 Windows 用户名。

## 下载

前往 [**Releases**](https://github.com/LinYiZhiYao/TsuruLauncher-Rust/releases/latest)：

| 文件 | 说明 |
|------|------|
| `Tsuru-Launcher-Rust-Setup-v2.0.4.exe` | **安装版（推荐）**：仅 ~6 MB，自带安装向导、`WebView2Loader.dll`、开始菜单/桌面快捷方式与干净卸载，免 .NET 运行时 |
| `Tsuru-Rust-v2.0.4.zip` | **便携压缩包**：内含 `TsuruLauncher.exe` 与 `WebView2Loader.dll`，整包解压后双击即用，不写注册表 |
| `SHA256SUMS.txt` | 发布产物 SHA-256 校验值 |

**运行要求**：Windows 10 / 11（64 位），系统自带 Microsoft Edge WebView2 运行时（Windows 11 已预装；Windows 10 若缺失可从 [Microsoft 官网](https://developer.microsoft.com/microsoft-edge/webview2/) 安装）。

> [!WARNING]
> **只从本仓库 [Releases](https://github.com/LinYiZhiYao/TsuruLauncher-Rust/releases) 或姊妹仓库 [TsuruLauncher Releases](https://github.com/LinYiZhiYao/TsuruLauncher/releases) 下载。**
> 第三方二次打包可能被篡改。

## 从源码构建

需要 [Rust 工具链](https://rustup.rs/)（1.80+，支持 `msvc` 或 `gnu` target）与 Windows 10/11。前端纯原生 ES Modules，**零 `npm` / Node 构建依赖**。

```bash
git clone https://github.com/LinYiZhiYao/TsuruLauncher-Rust.git
cd TsuruLauncher-Rust/src-tauri

# 开发调试构建
cargo build

# 正式 Release 构建（开启 ThinLTO + 符号裁剪，产出单文件约 11 MB）
cargo build --release
```

产物位于 `src-tauri/target/release/tsuru-launcher.exe`。

### 命令行调试与截图入口

```bash
tsuru-launcher.exe --page home --no-splash
tsuru-launcher.exe --page resources --theme light --accent green --no-splash
tsuru-launcher.exe --page home --theme dark --accent obsidian --home-grid --no-splash
tsuru-launcher.exe --page settings --privacy --screenshot out.png --screenshot-delay 1500
```

## 项目结构

```text
TsuruLauncher-Rust/
├── dist/                          纯原生零构建前端（ES Modules + iOS 26 CSS + Three.js）
│   ├── index.html                 壳层框架、开屏预加载与全局遮罩层
│   ├── styles.css                 iOS 26 液态玻璃、缎面光学按钮与全自绘毛玻璃下拉样式
│   ├── theme.js                   浅色 / 深色 / OLED 纯黑 + 8 组色板 + 实时通透度引擎
│   ├── motion.js                  19 点谐振弹簧引擎、2 轴 FLIP 滑块、双层追光与惯性滚轮
│   ├── app.js                     全局状态、IPC 调度、自定义玻璃下拉与快捷键引擎
│   ├── pages-main.js              首页 / 版本选择 / 资源站 / 资源详情 / 实例库 / 下载管理
│   ├── pages-extra.js             3D 皮肤选择器 / 7 栏版本设置（含配置编辑与材质预览） / 启动日志 / 右侧栏
│   ├── pages-lab-settings.js      实验室 12 工具（含 NBT / P2P / 实例对比 / 坐标圆环蓝图） / NCRE 620 题 / 设置中心
│   └── assets/                    默认壁纸、图标与 Three.js WebGL 3D 皮肤预览器
├── src-tauri/
│   ├── Cargo.toml                 Rust 依赖与 ThinLTO Release 配置
│   ├── tauri.conf.json            Tauri v2 窗口与无边框配置
│   ├── assets/                    内置 9 套官方默认皮肤与 620 题 NCRE Python 题库
│   └── src/
│       ├── main.rs                Tauri 入口、CLI 参数解析与全局文件拖放监听
│       ├── commands.rs            121 项前后端 IPC 命令桥接与无损窗口截图命令
│       └── core/                  auth / dpapi / config / minecraft / mojang / loader /
│                                  modrinth / mods / bisect / game_options / world_tools /
│                                  nbt / p2p / fps_doctor / telemetry / storage / share_code /
│                                  importer / updater / skin / java / crash / server_ping /
│                                  quiz / ai_tools / parity_services / win_dialog
└── docs/screenshots/              README 实机验收截图
```

## 版本历史

### v2.0.4 — 32 路滑动窗口防卡死补全 + Markdown 嵌套徽章修复 + 安装弹窗版本兼容校验
- **彻底解决启动前核心补全卡在 `48/424`、`72/424` 停滞问题**：将 `mojang.rs` 锁步 `chunks(24)` 批次屏障重构为 `tokio::task::JoinSet` 32 路滑动窗口并发，配备 6s 建连 / 9s 读超时 / 12s 单节点硬超时、BMCLAPI 双节点快切与 10 连败自适应熔断切官方 CDN、250ms 实时跳动进度与准确总体积统计，单个慢节点不再拖垮整批下载。
- **修复 Modrinth 详情顶部 `@@LNK_0@@` 占位符泄漏**：`renderMarkdown` 改用 Unicode 私有区哨兵 + 多轮嵌套还原，彻底修复 `[![badge](img)](url)`、HTML 注释与 `</img>` 渲染问题，翻译管线同步跳过徽章/图片/HTML 原样直通。
- **资源安装弹窗新增全品类版本与加载器兼容校验**：支持 Mod / 资源包 / 光影 / 数据包，弹窗自动优先选中兼容实例、按兼容度排序并逐行标注 `兼容` / `近似版本` / `版本不匹配`；选中不匹配实例（如 `26.1+` 资源包选中 `1.8.9`）时立刻弹出醒目红色警告并切换按钮为「仍要安装（版本不匹配）」。

### v2.0.3 — 全链路单任务取消引擎 + EasyTier & 启动核心补全全量接入下载队列
- **全链路单任务实时取消（`CancelSignal` + `tokio::select!`）**：下载队列每条进行中任务及内联 JRE / EasyTier 进度条均配备 **「取消」** 按钮（清空全部亦会先中止活跃下载），毫秒级中断挂起 HTTP 流与 ZIP 解压并自动清理 `.staging` / `.tsuru.part` 临时文件，取消后支持单任务一键 **「重试」**。
- **EasyTier 联机核心 & 启动前核心补全接入统一队列**：EasyTier 内核下载（按镜像偏好优先 `gh-proxy`）、Vanilla/加载器实例安装及启动前缺失依赖库/资源 16–24 路并发补全（正常完整启动零噪音快速跳过）全部流式上报实时速率 `MB/s` 与百分比至下载队列与顶栏胶囊。

### v2.0.2 — Adoptium JRE 实时下载进度队列 + 清华 TUNA 国内高速镜像

- **JRE 下载全面接入「下载进度」队列 + 实时进度条**：在设置、版本设置或启动预检点击下载 JRE 8 / 17 / 21 / 25 后，立即加入「下载进度」队列并点亮顶栏「下载中」胶囊；流式实时推送已下载 MB / 总 MB、`KB/s` / `MB/s` 网速、精确百分比与 ZIP 解压进度（支持 60fps 原地 DOM 刷新零闪烁、失败重试，按钮下方同步展示内联进度条与「查看下载进度 →」直达按钮）。
- **清华 TUNA 国内高速镜像优先**：Adoptium JRE 下载自动优先走 `mirrors.tuna.tsinghua.edu.cn/Adoptium`（国内满速几秒下完），失败时自动回退至 `gh-proxy` 与 Adoptium 官方源；**27 项 Rust 单元测试 0 警告通过**。

### v2.0.1 — 启动卡死根治 + Java 25 兼容引擎 + 缺失依赖库自动补全热修

- **彻底根治「点击启动游戏 UI 卡死」死循环 Bug**：修复 `toast()` 在连续弹出 ≥4 条通知时 `while (stack.children.length >= 4) dismissToastNode(...)` 因退场动画 190ms 异步移除导致主线程 100% 死锁卡死的致命 Bug；同时为「开始游戏」加装防重入启动锁 `S.launching` 与已退出 PID 追踪集合，杜绝双击并发拉起双进程与顶栏永久卡在「正在运行」。
- **智能 Java 版本兼容性校验（根治 MC 26.4+ `UseCompactObjectHeaders` 与 MC 1.8.9 误选 Java 21）**：前后端统一按 `required_java` 严格校核版本兼容性（MC 26.4+ 强制 Java 25+，MC ≤ 1.16.5 匹配 Java 8~17），自定义路径不兼容时自动回退至兼容运行时或由 Flight Check 弹窗提供「一键安装 Adoptium JRE 25」（内置国内 `gh-proxy` 加速兜底），安装完成后自动续跑预检。
- **启动前缺失依赖库与资源自动 16/24 路并发补全**：自动检测并补齐父/子版本缺失的 Windows 依赖库、客户端 JAR 与音效/语言资源（健康实例 `<5ms` 零开销），实时在启动日志台输出补全进度；自动创建 MC 26.4+ 所需的 `natives-rs/{java,jna,lwjgl,netty}` 子目录，并按 Maven `group:artifact[:classifier]` 去重类路径消除 Forge/Vanilla 模块冲突。
- **启动提速与日志流优化**：停止递归扫描 `C:\Program Files\Microsoft` 全目录（仅检索 JDK/JRE 目录）、Java 探测改为多线程并行 + 60s 内存缓存、`launch_instance` 同步 I/O 全移入 `spawn_blocking`、启动日志改用单句柄 `BufWriter` 杜绝逐行开关文件卡顿；**26 项 Rust 单元测试全部 0 警告通过**。

### v2.0.0 — Rust + Tauri v2 旗舰大版本（32 大创新功能 + 全库安全加固 + 24 项单元测试）

- **跨启动器一键迁移导入（`core/importer.rs`）**：自动发现本机 Prism Launcher / MultiMC / Modrinth App 实例，同时支持手动选择任意 PCL2 / HMCL / `.minecraft` 实例文件夹；可勾选迁移 `mods`、存档（同名世界自动追加 `-imported` 后缀防覆盖）、资源包/光影与 `config`/`options.txt`。
- **启动前健康预检拦截（Pre-Launch Flight Check）**：每次启动前毫秒级检查缺失账号、缺失 Java 运行时（支持自定义便携 JDK 路径）、冲突/重复 Mod 与内存余量，阻断性异常弹出液态玻璃一键修复卡（装 JRE / 禁用冲突 Mod / 登录），同时保留「忽略风险强制启动」逃生口。
- **首页信息网格最近世界 QuickPlay 一键直进 & Apple 键盘快捷键速查表**：首页网格卡片直接为最近存档提供「直进」按钮（MC 1.20+ `--quickPlaySingleplayer`）；按 `?` 或 `Ctrl+/` 随时呼出全站快捷键与文件拖放手势速查表。
- **17 项深度对抗安全与稳定性审计全清零**：
  - 修复超长中文/UTF-8 崩溃日志字符边界截断 Panic、修复远程服务器 Favicon/MOTD XSS 风险并严格校验 PNG Base64 与体积上限；
  - 全面封堵 `resolve_game_dir` / 存档备份还原 / `config` 编辑器路径穿越（`is_safe_single_segment` + `canonicalize` 白名单），还原 ZIP 先验包+防炸弹限流（512MB/2GB）再入回收站；
  - 修复 PowerShell 剪贴板路径环境变量注入与 `.bat` 元字符转义，为 Deflate 分享码与 `pack.mcmeta`/`pack.png` 增加防解压炸弹上限；
  - EasyTier P2P 升级 Windows `BCryptGenRandom` 真加密随机令牌、严格校验邀请码防 CLI 参数注入与回环死循环、`SO_REUSEADDR` 多播端口复用、流式下载完整性校核与 2.5s 无锁超时 Peer 查询；
  - 修复 `launch-exit` 时长双倍叠加与手动强杀误弹崩溃窗、并发会话日志全局原子落盘、异步输入防竞态序列号、同页工具切换强制刷新与 glTF 3D 皮肤行走骨骼动画。
- **24 项 Rust 单元测试 100% 通过 + 0 警告编译**（含 UTF-8 截断、路径穿越防护、邀请码注入拦截、CSPRNG、NBT、二分排查、无损选项回写、存储分析与跨启动器迁移回归测试）。

### v1.2.0 — Rust + Tauri v2 全量对等与深度打磨版（与 WPF v1.2.0 同步）

- **Apple iOS 26 × Linear 视觉体系全面升级**：浅色冷霜画布分层与多层光学阴影、内嵌磨砂分段轨道 + 悬浮缎面白滑块（彻底告别大面积荧光色堆砌）、防双重模糊 `.inset-card` 层级、Apple Spotlight 无边框 `Ctrl+K` 面板、macOS 风格实时启动日志终端、结构化 Java 运行时卡片（含版本/发行商与推荐标签）、`localStorage` 同步主题缓存（零启动闪烁）。
- **50 项前后端实测 Bug 彻底清零**：
  - **Rust 后端**：补齐 Quilt / NeoForge 完整加载器安装与 Forge / OptiFine CLI 自动安装；修复 Forge 1.17+ `--add-opens` 参数去重崩溃、MC ≤ 1.12.2 重复参数与 `--server/--port` 直连、Java 21~23 分代 ZGC 版本判断、`assets/objects` 24 路并发拉取与库 SHA-1 校验、3000 行滑动窗口防卡死日志流与 GBK 防崩；`ShellExecuteW` 原生打开链接修复微软 OAuth `&` 截断；PowerShell 对话框全量 UTF-8 修复中文路径乱码；`.mrpack` 导入导出 Zip Slip 严格拦截与加载器依赖写入；128×128 高清皮肤缩略图 UV 缩放；Modrinth `/versions?ids` 批量拉取最新 40 版本提速 30 倍（根治 MCIM 大项目详情超时空白）与完整 CurseForge 详情页支持；Mojang / BMCLAPI 版本清单双源并发竞速 + 磁盘离线缓存；版本目录 `WalkDir` 深度扩容至 6 层自动发现官方内置 Java 运行时。
  - **前端全页面**：修复 Modrinth 一键安装 `primary_file_url`、崩溃日志 `explanation`/`fix_hint`、NCRE 620 题统计/真题筛选/Fisher-Yates 真乱序/自动判题、最近世界存档字段、AI 工具本地版本号、模组大小与版本显示、版本设置真正按实例独立持久化、下载失败任务真实重试、安装进度与后台配置实时事件同步、弹窗缩放态 FLIP 滑块像素级对齐、滚轮惯性与拖动滚动条冲突。
- **28 大重磅旗舰创新功能**：
  - **流式下载字节级实时进度与 MB/s 速率**：升级底层资源下载为异步流式分块拉取，下载队列实时呈现精确百分比、已下载/总 MB 与即时速率（`KB/s` / `MB/s`）。
  - **本地单人世界 QuickPlay 一键直进**：在「版本设置 → 世界」富信息存档卡片直接点击「直进世界」，通过 MC 1.20+ `--quickPlaySingleplayer` 跳过标题画面秒进指定存档。
  - **3D 皮肤动作台（呼吸/行走/旋转/定格）& 透明立绘 PNG 导出**：Three.js 3D 预览新增 4 种姿态动作切换，支持一键导出无背景高清 3D 角色立绘 PNG（做头像/视频封面利器）。
  - **实验室第 12 工具 · 坐标换算与像素圆环建筑蓝图**：主世界↔下界 1:8 坐标、Chunk 区块与 `.mca` 区域文件实时换算 + `/tp` 指令一键复制；内置可调半径（3~36 格）空心/实心像素圆环建筑蓝图，自动显示中心对称轴、顶边格数与方块组数（`×64`）。
  - **实例 Mod 轻量化分享码（`TSURU-MODS-...`）**：免打包上传几百 MB 整合包！单次批量识别已装模组 SHA-1 指纹并 Deflate 压缩成极简文本码，发微信/QQ/Discord 给好友粘贴即可 4 线程并发同步完全一致的 Mod 组合（配合 EasyTier P2P 联机房间，两步零门槛开黑）。
  - **一键精选配方中心（Starter Recipes）**：内置「极致高帧电竞」「电影级光影画质」「生电红石效率」「原版增强 QoL」4 套精选方案，按当前实例加载器（Fabric/Quilt 或 Forge/NeoForge）自动适配并实时检测已装状态，4 线程并发极速装齐。
  - **按正版玩家名一键拉取 3D 皮肤**：皮肤选择器输入任意 Minecraft Java 正版用户名即从 Mojang 官方接口拉取皮肤纹理并直接载入 Three.js 3D 预览与本地皮肤库。
  - **4 线程并行批量安装 + 实时进度事件流**：购物袋、FPS Doctor 优化全家桶、精选配方与好友分享码全面升级 4 路异步并发下载并实时推送进度条。
  - **Apple 风格磁盘空间透视镜（Storage Lens）**：并发扫描 `.minecraft` 与所有版本目录，用多色分段空间条与实例体积排行榜清晰展示模组/存档/材质/运行库/备份/日志占用，一键清理旧日志、崩溃报告与缓存瘦身。
  - **AI 脱敏崩溃诊断提问包 & 最新崩溃一键加载**：崩溃弹窗与实验室一键读取实例最新 `crash-reports` / `latest.log`，自动脱敏 Windows 用户名与 `--accessToken`，打包实例环境、显卡、启用模组与精炼堆栈生成高信噪比 Markdown 提问包，一键复制直贴 ChatGPT / Claude / DeepSeek。
  - **Mod 可视化更新预览与勾选升级**：单次 SHA-1 批量拉取 Modrinth 可更新列表，弹窗逐条呈现 `旧版 → 新版` 与更新日志摘要，支持自由勾选、升级前自动备份旧 JAR 至 `mods/.backup/` 并做 SHA-1 校验原子替换。
  - **0ms 资源站 LRU 内存缓存**：资源分类切换、翻页与详情返回内置 5 分钟 TTL LRU 缓存，二次浏览 0ms 瞬开零闪烁（点「刷新」或切换镜像源即时穿透更新）。
  - **帧率体检与硬件智能优化（FPS Doctor）**：零延迟通过 Win32 注册表与 `sysinfo` 识别本机显卡/CPU/物理内存，对当前实例输出 `0–100` 环形评分（`S/A/B/C`），一键修复堆内存、分代 ZGC、`options.txt` 帧率瓶颈，并支持按当前加载器（Fabric/Quilt 或 Forge/NeoForge）一键批量补齐 Sodium / Lithium / FerriteCore / Entity Culling / ImmediatelyFast（或 Embeddium / ModernFix）优化全家桶。
  - **游玩热力图 & 10 项真实成就墙**：后台持久化记录每次启动的时长、实例占比、峰值内存与崩溃次数，在弹窗内呈现近 30 周 GitHub 风格活跃度热力图、连续打卡天数、实例时长分布与 10 项真实数据驱动成就。
  - **顶栏实时性能灵动胶囊 & 卡死强杀**：游戏运行期间每 2 秒采样单进程真实内存（RSS GB）、CPU 占比与运行时长显示在顶栏状态胶囊，卡死时可一键「强杀」整棵进程树。
  - **资源站「批量安装购物袋」+ 智能兼容高亮 + 图库灯箱**：浏览资源站可点 `+ 清单` 把多个 Mod / 资源包 / 光影加入底部悬浮购物袋一键装入当前实例；资源详情自动高亮 `✓ 匹配当前实例` 的兼容版本，图库支持高清灯箱 + 方向键切图。
  - **资源包 `pack.png` 富卡片 + 内置 Mod 配置文件编辑器 + 导出 `.bat`**：直接解析 `.zip`/文件夹资源包的真实图标、`pack.mcmeta` 简介与 MC 版本标签；版本设置新增「配置」分栏，分栏编辑 `config/*.json|toml|properties|cfg`（支持 JSON 一键格式化，保存前自动备份 `.bak` 防改坏）；启动准备支持一键导出独立双击 `.bat` 脚本。
  - **实验室第 11 工具 · 实例 Mod 对比与同步器**：左右并排对比任意两个本地实例的共同 Mod、各自独有 Mod 与同名版本差异，一键把独有 Mod 跨实例复制同步。
  - **真实 64×64 像素皮肤头像 & 10 题动态每日挑战**：右侧栏自动从当前账号皮肤截取正面 + 帽子层叠加渲染高清像素头像；每日挑战扩展为 10 题轮换池并支持换题与打卡。
  - **EasyTier P2P 联机房间升级（并发中继测速 + 双节点容灾 + 邀请码预检）**：内置 TCP / WS / WSS 多协议社区公益节点并发测速优选（自动规避晚高峰拥堵或端口限制），支持主/备双中继容灾与访客端粘贴邀请码实时解码预检；保持零 UAC `--no-tun` 端口转发与局域网广播。
  - **Mod 二分排查助手（Binary Search Bisect）**：整合包一启就崩时，状态持久化至 `tsuru_bisect.json`，自动将启用 Mod 折半禁用/恢复，每轮仅需点「正常 / 崩溃」，6 轮即可从 60+ 模组精准锁定问题 Mod 并自动恢复其余全部模组。
  - **游戏设置可视化调优（`options.txt` + `optionsof.txt` + Sodium）**：版本设置新增「游戏优化」独立分栏，免进游戏直接可视化调校渲染/模拟距离、帧率上限、画质、粒子、语言、FOV、**Gamma 超限夜视 1000%**、Sodium 剔除管线与 4 套一键预设（无损回写不丢未知键）。
  - **Mod 冲突体检与前置勾选**：离线解析 Fabric / Quilt / Forge / NeoForge 模组清单，一键体检重复 ID、加载器不兼容、显式 `breaks` 冲突与缺失前置（一键禁用冲突副本或直跳资源站补装）；资源安装弹窗新增批量解析前置依赖勾选清单（自动标注已安装状态）。
  - **存档富信息 + 一键 ZIP 备份还原 + 截图画廊**：纯 Rust 零外部依赖 NBT 解析器直接读取 `level.dat` 呈现世界图标、模式、难度、天数、版本与一键复制种子，支持跳过 `session.lock` 热备份 ZIP 与防误删回收站还原；游戏截图 3 列高清照片墙支持大图灯箱预览与一键复制图片到 Windows 剪贴板。
  - **多服务器监控台 & `servers.dat` 一键导入**：右侧栏新增服务器收藏与快捷切换，支持并发探测全列表 MOTD / 图标 / 延迟 / 在线人数，直接读取游戏 `servers.dat` 同步多人服。
  - **应用内 SHA-256 校验安全热更**：GitHub Releases 检查更新后支持流式下载安装包、实时进度条、严格比对 `SHA256SUMS.txt` 防篡改校验并自动拉起安装向导。
  - **实验室第 9 工具 · NBT 结构浏览器**：自动识别 GZip / ZLib / Raw NBT，支持一键加载本机 `level.dat` / `servers.dat`、实时搜索过滤、色标树形展开与 JSON 导出。
  - **核心 Rust 单元测试护航**：覆盖 NBT 解析、Mod 二分排查闭环、无损 `options.txt`/Sodium 回写、P2P 双中继邀请码、配置 `.bak` 备份、实例 Mod 对比与 FPS Doctor 评分模型（`cargo test` 全量通过）。
- **全量功能 1:1 对齐 WPF v1.2.0**：微软正版 / 外置 / 离线登录（DPAPI 加密）、多实例管理、全加载器安装、Modrinth / CurseForge + MCIM 国内镜像双源资源站、`.mrpack` 拖放导入导出、Three.js 3D 皮肤预览与自动续期上传、6 栏版本设置、服务器 Ping 直连、`Ctrl+K` 快捷命令面板、实时启动日志与 `mclo.gs` 脱敏分享、实验室 9 工具与 620 题 NCRE Python 刷题模拟考。
- **极致原生体积与零警告编译**：Rust ThinLTO 优化输出轻量化单文件可执行程序，全库 **0 编译警告 / 0 错误**，内置隐私模式用户名与路径全脱敏。

## 姊妹仓库与鸣谢

- [**TsuruLauncher（WPF / .NET 8 原版）**](https://github.com/LinYiZhiYao/TsuruLauncher) — 同步维护的 C# / WPF 桌面原版
- [Tauri v2](https://v2.tauri.app/) — 安全高效的 Rust 跨端桌面应用框架
- [Axolotl Launcher](https://github.com/axolotl-launcher) — 动效曲线与界面风格灵感来源
- [Modrinth](https://modrinth.com/) · [CurseForge](https://www.curseforge.com/) · [BMCLAPI](https://bmclapi2.bangbang93.com/) · [MCIM](https://mod.mcimirror.top/)

## 许可

**GNU General Public License v3.0** —— 完整条款见 [LICENSE](LICENSE)。

你可以自由地使用、修改、分发本程序；但**衍生作品必须同样以 GPL-3.0 开源**，不能被闭源打包后分发。本程序不提供任何担保。

### 名称与标识不在授权范围内

GPL-3.0 授权的是**代码**，`Tsuru Launcher` 名称和 logo 不随之授权。Fork 或再分发时请换名换标识，并明确说明非官方版本。

---

<div align="right">

**林忆知遥**

</div>
