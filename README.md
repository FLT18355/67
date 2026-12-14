# 67

双窗格终端文件管理器，为键盘、鼠标和触屏操作设计。

[![Version](https://img.shields.io/badge/version-v0.0.0.a2o1-cba6f7?style=flat-square)](https://github.com/FLT18355/67)
[![Rust](https://img.shields.io/badge/Rust-2024-dea584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![ratatui](https://img.shields.io/badge/UI-ratatui-89b4fa?style=flat-square)](https://ratatui.rs/)
[![Platform](https://img.shields.io/badge/platform-Linux-a6e3a1?style=flat-square)]()

67 是一个用 Rust 和 ratatui 编写的终端文件管理器。它把两个目录并排放在同一个界面中，左侧和右侧可以独立浏览、选择和操作文件。界面使用 Catppuccin 配色与 Nerd Font 图标，同时支持键盘、鼠标和触屏输入。

## 界面

```text
┌────────────────────────────────┬────────────────────────────────┐
│ ~/projects/67                  │ ~/Downloads                    │
│ ↑ 上级目录                      │ ↑ 上级目录                      │
│ ▌  src                         │   screenshots                  │
│    Cargo.toml                  │   notes.md                     │
│    README.md                   │                                │
│    archive.tar.gz              │                                │
├────────────────────────────────┼────────────────────────────────┤
│ ↑↓ 浏览  Space 选中  Tab 切窗   │ h 上级  m 菜单  F2 设置  q 退出 │
└────────────────────────────────┴────────────────────────────────┘
```

## 特性

- **双窗格浏览**：左右两个目录同时可见，可独立切换和刷新。
- **鼠标与触屏**：单击选择，双击打开，右键打开操作菜单，滚轮浏览。
- **居中操作菜单**：根据当前光标或选中项动态显示可用操作，支持方向键四向选择。
- **文件详情**：查看类型、大小、符号链接目标、权限、所有者、用户组、时间戳、inode、硬链接、设备与磁盘占用。
- **批量新建**：一次创建多个文件或文件夹，名称之间用逗号分隔。
- **压缩与解压**：支持 tar、tar.gz、tar.xz、tar.bz2、tar.zst、zip、7z 等常见格式。
- **编辑器集成**：打开文件时暂停界面并调用 `$VISUAL` 或 `$EDITOR`。
- **全屏设置**：左侧选择设置分类，右侧调整选项；修改立即生效并自动保存。
- **TOML 配置**：主题、排序、隐藏文件、元信息列、删除确认均可持久化。
- **Nerd Font 图标**：为常见编程语言、文档、媒体、压缩包、配置文件及特殊目录提供独立图标。

## 性能

- 文件列表只构造当前可见的行，滚动和重绘开销不随目录项总数增长。
- 默认按名称排序时延迟加载文件尺寸与时间；进入大目录不需要等待所有文件的 `stat`。
- 目录读取避免重复 `stat`，排序使用缓存键，减少比较期间的字符串分配。
- 压缩工具检测结果会缓存，鼠标与滚轮事件会合并成批次处理，减少重复重绘。

## 安装

需要 Linux、Rust 2024 edition 工具链，以及支持 Nerd Font 的终端字体。

```bash
git clone https://github.com/FLT18355/67.git
cd 67
cargo build --release
./target/release/67
```

也可以安装到 `$PATH`：

```bash
cargo install --path .
67
```

启动时传入两个目录，可以分别指定左右窗格：

```bash
67 ~/projects ~/Downloads
```

只传入一个目录时，右窗格会自动选择一个默认目录。

## 快捷键

| 按键 | 功能 |
| --- | --- |
| `↑` `↓` / `j` `k` | 上下移动 |
| `PageUp` / `PageDown` | 快速翻页 |
| `Home` / `End` | 跳到首项 / 末项 |
| `Enter` / `l` | 打开文件或进入目录 |
| `Backspace` / `h` | 回到上级目录 |
| `Tab` / `←` `→` | 切换左右窗格 |
| `Space` | 选中当前项并向下移动 |
| `a` | 全选或取消全选 |
| `m` / 右键 | 打开操作菜单 |
| `n` / `t` | 新建文件夹 / 文件 |
| `i` | 查看详细信息 |
| `r` | 重命名 |
| `d` | 删除 |
| `x` | 使用系统默认程序打开 |
| `e` / `E` | 解压到当前窗格 / 对面窗格 |
| `z` | 打开压缩设置 |
| `F2` / `,` | 打开全屏设置 |
| `F5` / `Ctrl+r` | 刷新 |
| `F1` / `?` | 查看帮助 |
| `Esc` | 清空选择或关闭弹窗 |
| `q` / `Ctrl+c` | 退出 |

## 压缩格式

解压依赖系统中对应的命令行工具：

| 格式 | 解压工具 |
| --- | --- |
| `.tar` | `tar` |
| `.tar.gz` / `.tgz` | `tar` + `gzip` |
| `.tar.xz` / `.txz` | `tar` + `xz` |
| `.tar.bz2` / `.tbz2` | `tar` + `bzip2` |
| `.tar.zst` | `tar` + `zstd` |
| `.zip` | `unzip` |
| `.7z` / `.rar` | `7z` 或 `unrar` |
| `.gz` / `.xz` / `.bz2` / `.zst` | 对应的单文件解压工具 |

创建压缩包时支持 `tar`、`tar.gz`、`tar.xz`、`tar.bz2`、`tar.zst`、`zip` 和 `7z`。缺少某个工具时，格式选择器会给出提示。

## 配置

配置文件位于：

```text
~/.config/67/config.toml
```

如果设置了 `XDG_CONFIG_HOME`，则使用 `$XDG_CONFIG_HOME/67/config.toml`。

示例：

```toml
[appearance]
theme = 0
show_meta = true

[browse]
show_hidden = false
dirs_first = true
sort = "name"

[actions]
confirm_delete = true
```

`sort` 可选 `name`、`name_desc`、`size`、`modified`。主题按顺序为摩卡、玛奇朵、法式烘焙、拿铁、紫糖。

编辑器通过环境变量选择：

```bash
export VISUAL=nvim
export EDITOR=vim
```

如果两者都没有设置，会回退到 `vi`。

## 开发

```bash
cargo build
cargo build --release
```

项目主要模块：

- `src/ui.rs`：主界面、窗格与列表渲染
- `src/overlays.rs`：操作菜单与帮助
- `src/dialogs.rs`：确认、冲突与输入对话框
- `src/popups.rs`：文件详情与压缩弹窗
- `src/settings_view.rs`：全屏双栏设置
- `src/fsx.rs`：目录读取、文件操作与类型识别
- `src/archive.rs`：压缩与解压

## 版本

当前版本：`v0.0.0.a2o1`

这是第一个公开版本的性能修订。双窗格交互、悬浮菜单、文件详情、批量新建、常用压缩格式与全屏设置界面均已稳定；本次更新重点优化了大目录下的滚动和重绘开销。
