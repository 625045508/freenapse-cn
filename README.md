<p align="center"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo-wordmark.svg">
  <img src="assets/logo-wordmark-light.svg" alt="freenapse" width="360" height="80">
</picture></p>

# freenapse 中文版（免安装）

雷蛇鼠标的轻量替代品：一个约 1.2 MB 的单文件 exe，不用装雷云（Synapse），
DPI、回报率、按键、宏、传感器、电源和灯光设置全部存在鼠标自己的板载内存里。

本仓库是 [MatthewSaintBull/freenapse](https://github.com/MatthewSaintBull/freenapse) 的
**简体中文分支**（基于上游 v0.5.4，界面与提示全部汉化，逻辑与协议未改动）。
原版说明见 [README.en.md](README.en.md)。

汉化工作由 **DeepSeek Harness** 完成：用它的代码工具链对全部 Rust 字符串字面量做了精确替换（931 处，
不碰键值、宏名与协议字段），把界面字体换成 Microsoft YaHei，修好中文文案与 `starts_with`、
按钮分类等逻辑的耦合，并用 `cargo test`（58 项）与逐页截图验收。编译出的单文件 exe 已附在
[Releases](https://github.com/625045508/freenapse-cn/releases) 里，不用自己装 Rust。

### 与上游同步

当前版本 **0.5.4**，对应上游 `MatthewSaintBull/freenapse` 的 `e52a9e9`（0.5.4 打包清单提交）。
上游仓库已作为 `upstream` 远端接在本仓库历史里，以后的同步就是
`git fetch upstream && git merge upstream/main`。

0.5.4 相对 0.5.1 的内容（设备表部分已同步并汉化）：

| 鼠标 | 状态 |
|---|---|
| **Viper V3 Pro**，有线或经 HyperSpeed / HyperPolling 接收器 | 已验证 |
| **Basilisk V2**（13 个按键全部可改、板载宏、logo 与滚轮灯光） | 已验证 |
| **Pro Click V2 Vertical**（经 HyperSpeed 接收器） | 已验证 |
| **Basilisk V3**（13 个按键，含滚轮模式键；暂无灯光） | 已验证 |
| **Viper V3 Pro SE**，有线或经 HyperSpeed 接收器 | 已验证 |
| **Basilisk V3 Pro**，有线或经 Mouse Dock Pro（13 个按键；暂无灯光） | 已验证 |
| **Viper V2 Pro**（有线 0x00A5 / 经原装接收器 0x00A6） | 已验证（本分支实测有线行） |
| **Viper 8KHz**（0x0091，有线，HyperPolling，无电池） | 已验证（本分支实测） |
| DeathAdder V3 Pro 有线 | 主人正在测试 |
| DeathAdder V4 Pro、DeathAdder V3、Viper V3 HyperSpeed、Viper Mini SE、Cobra Pro、经 HyperSpeed 接收器的 Basilisk V3 Pro | 已列出，只读，等主人确认后才能写 |
| 其它任何雷蛇鼠标 | 以只读方式打开 |

- **Viper V2 Pro**（有线 0x00A5 / 接收器 0x00A6）已验证：5 个主键加 DPI 键，滚轮两个方向
  不参与分配。上游只验证了接收器那一行；有线行由本分支的主人在 2026-11-30 接线上实测：
  `probe` 应答与接收器一致（固件 2.1、加速度与角度被拒、6 个按键、1 个板载配置），
  回报率改 500 Hz、`back` 改 `key:f13`、DPI 档位改 800/1600 都能读回，随后已还原。
  Hypershift 层是本机唯一没写过的部分。另外，未验证的型号拒绝读取加速度时不再中断整次
  写入，其余设置照常下发。
- **Viper V3 Pro SE**（有线 0x00DE / 接收器 0x00DF）进入已验证列表：两行都是经典回报率
  命令，角度与动态灵敏度可读，8 个按键，一个板载配置；传感器跟踪写入还没人试过，
  所以那一页仍然关闭。
- **Basilisk V3 Pro**（有线 0x00AA）与 **Mouse Dock Pro**（0x00A4）已验证：13 个按键
  （与 Basilisk V3 同一套默认值）、一个配置文件共用三条链路；dock 走 HyperPolling，
  回报率上限 8000 Hz。
- **Viper 8KHz**（0x0091）由本分支的主人在 2026-11-30 实测并标为已验证：固件 1.0，只用
  HyperPolling 命令（经典回报率命令被拒，本机报 2000 Hz 起），没有电池、没有角度、没有
  加速度，两个板载配置；回报率、DPI、DPI 档位与按键改写都能读回。它的侧面按键在硬件上
  是 `0x04 = forward`、`0x05 = back`，和默认表的叫法相反；`status` 里的「电池：无（有线）」
  靠新加的 `battery false` 标记跳过休眠与低电量两项，否则一次 `apply` 会被「不支持」打断。
- 同一只是鼠标右侧那两颗出厂绑成音量加减的按键：固件把它们放在 `0x06`（音量减，媒体码
  `0x00ea`）和 `0x07`（音量加，`0x00e9`），原来的表里没有，所以谁也改不了。本分支把它们加进
  `VIPER_8K_BUTTONS`，在自定义页显示为「右上侧键 / 右下侧键」，可以改成任意按键、宏或程序；
  `default` 会把音量加减写回去。
- 顺带修掉一个中文串外泄：`mouse:` 之后的滚轮名一直是「向上滚动 / 向下滚动」，现在配置值
  统一回 `scroll-up` / `scroll-down`，只有窗口里的说明文字才显示中文。
- 调试版新增 `FREENAPSE_TREAT_UNLISTED=1`，把鼠标当成表里没有的型号打开，
  方便在没有那只鼠标时试「未列出」的路径。

### 发布方式

CI（`.github/workflows/ci.yml`）只做 `cargo fmt --check`、`clippy -D warnings`、
`cargo test` 和编译，产物作为 artifact 存档；**Release 由人工在网页上建**，
这样发布说明能写成中文。步骤：同步上游 → 本地 `cargo build --release` 出 exe →
把 `release/freenapse-cn-<版本>.exe` 挂到新 Release（标签 `v<版本>-cn`）。
上游原本的「tag 自动发版」作业在本分支被移除，因为它的发布说明取自英文
`CHANGELOG.md`，且 `-cn` 标签在 `CHANGELOG.md` 里没有对应小节。

---

## 直接使用（免安装）

0. 从 [Releases](https://github.com/625045508/freenapse-cn/releases) 下载
   `freenapse-cn-0.5.4.exe`（约 1.2 MB），需要的话改名成 `freenapse.exe`。
1. 把它放到一个固定目录，例如 `C:\Tools\freenapse\`。
2. 双击运行：默认在托盘里常驻，右键托盘图标就有菜单；想看设置窗口，点菜单里的
   **设置…**，或者用命令行 `freenapse.exe ui`。
3. 想开机自动启动：设置页里打开 **开机启动**（只往注册表 `HKCU\...\Run` 写一条，不装服务）。

程序不写系统目录，也不需要管理员权限。删除 exe 就是卸载；
配置在 `%APPDATA%\freenapse\config.toml`，日志同样是这个目录。

> 鼠标未验证的型号默认**只读**。测试写入需要你在 **设备** 页手动打开
> 「允许写入这只鼠标」，风险自担。

## 汉化范围

- 设置窗口全部页面（自定义 / 性能 / 校准 / 电源 / 游戏 / 设备 / 路线图 / 设置）、
  侧栏、卡片说明、按钮、开关、状态提示、确认框、录制与宏编辑的说明文字。
- 托盘菜单与提示气泡：电量、休眠、DPI、回报率、游戏配置、更新提示。
- 命令行：`status`、`dpi`、`polling`、`buttons`、`macro`、`lighting`、`pair` 等
  子命令的输出与错误信息，以及 `--help`/用法说明。
- 保留英文的部分：鼠标型号名（Viper V3 Pro 等）、`Hypershift`、`DPI`、`Hz`、
  `profile:`/`key:`/`macro:` 这类配置键值、`probe` 探测报告（要贴到上游 GitHub
  issue，保持英文方便维护者对照）。

字体：界面字体优先用 **Microsoft YaHei UI / 微软雅黑**，缺字体时回退 Segoe UI；
图标仍用 Segoe Fluent Icons。

## 常用命令

```
freenapse.exe                # 托盘模式（等同 --tray）
freenapse.exe ui             # 打开设置窗口
freenapse.exe status         # 设备、电量、DPI 档位、回报率、传感器、配置
freenapse.exe dpi 800 1600   # 设置 1~5 个 DPI 档位
freenapse.exe polling 1000   # 回报率 125 / 500 / 1000 / 2000 / 4000 / 8000
freenapse.exe buttons        # 列出按键与当前分配
freenapse.exe apply -v       # 把配置文件里的每一项重新写入鼠标
freenapse.exe import         # 从鼠标读回设置，重建配置文件
freenapse.exe profile 2      # 切换板载配置
freenapse.exe macro list     # 宏列表（录制在设置窗口的“宏”区）
freenapse.exe lighting logo breathing
freenapse.exe pair           # 接收器配对
freenapse.exe probe          # 探测未知鼠标（输出贴到上游 issue）
```

加 `--log` 会在配置目录里写 `hid.log`，记录和鼠标的每一次通信。

## 从源码构建

需要 Rust 的 `stable-x86_64-pc-windows-gnu` 工具链和 mingw-w64
（`rust-toolchain.toml` 已固定目标；GNU 工具链在**不含空格**的路径下最稳）：

```
cargo build --release
# 产物：target\release\freenapse.exe
```

只改文案时也可以直接 `cargo test`，仓库自带 58 个单元测试。

## 目录里都有什么

| 文件 | 说明 |
|---|---|
| `src/ui/` | 全部界面：自绘的 Win32 窗口（GDI 绘制，无 web 引擎） |
| `src/device.rs` | 鼠标型号表（谁支持什么、产品 ID、DPI 上限、回报率命令） |
| `src/protocol.rs`、`src/hid.rs` | 雷蛇 HID 协议与传输 |
| `src/config.rs` | `config.toml` 的读写与校验 |
| `src/tray.rs` | 托盘图标、菜单、气泡 |
| `src/macros.rs`、`src/player.rs` | 宏的录制、编码与播放 |
| `FEATURES.md`、`ROADMAP.md` | 支持矩阵与路线图（英文，上游原文） |

## 致谢与许可

- 上游：[MatthewSaintBull/freenapse](https://github.com/MatthewSaintBull/freenapse)，MIT 许可。
- 鼠标协议与型号数据来自 [OpenRazer](https://github.com/openrazer/openrazer) 社区。
- 本分支只做中文本地化，未改动通信协议；如遇功能问题请先对照上游版本复现。
- 与雷蛇（Razer Inc.）及 OpenRazer 项目均无隶属关系。
