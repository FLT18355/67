# 67

双窗格终端文件管理器，为键盘、鼠标和触屏操作设计。

[![Version](https://img.shields.io/badge/version-v0.0.0.a3-cba6f7?style=flat-square)](https://github.com/FLT18355/67)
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
│ ↑↓ 浏览  Space 选中  Tab 切窗   │ / 搜索  b 书签  m 菜单  q 退出  │
└────────────────────────────────┴────────────────────────────────┘
```

## 特性

- **双窗格浏览**：左右两个目录同时可见，可独立切换和刷新。
- **智能复制与移动**：遇到同名项会弹出冲突窗口，可选择跳过、覆盖、两边都留下（自动加 `(1)` 后缀）、改名后再放或取消。覆盖文件夹时会合并内容而不是整个删掉，一边是文件一边是文件夹时自动另存副本；同一目录里复制会自动生成 `(1)` 副本，跨文件系统移动会先完整复制再清理源文件。
- **鼠标与触屏**：单击选择，双击打开，右键打开操作菜单，滚轮浏览。
- **居中操作菜单**：根据当前光标或选中项动态显示可用操作，一次摆出 20 个按钮、两列平铺，方向键四向选择。
- **文件详情**：查看类型、大小、符号链接目标、权限、所有者、用户组、时间戳、inode、硬链接、设备与磁盘占用；选中文件夹时递归统计真实占用，先显示「统计中…」再由后台补上数字；多选时显示总大小、文件 / 文件夹 / 链接数量和递归统计。
- **批量新建**：一次创建多个文件或文件夹，名称之间用逗号分隔。
- **文件搜索**：按 `/` 输入关键字，默认只搜当前目录，`Tab` 切换递归搜索（递归扫描在后台跑，敲字不会卡，结果区会显示「搜索中…」）；结果里的关键字会高亮，`Enter` 直接跳转。
- **书签**：按 `b` 打开书签浮窗，顶部搜索路径，`Enter` 跳转，`Ctrl+t` 修改分类，`Ctrl+d` 删除；按 `B` 把当前目录或选中项收藏到最近使用的分类。
- **复制路径**：按 `y` 把选中项路径塞进剪贴板，自动挑选 `termux-clipboard-set` / `wl-copy` / `xclip` / `xsel`，都没有就走终端的 OSC 52。
- **快捷排序**：主界面按 `s` 依次切换名称 ↑ / 名称 ↓ / 大小 / 修改时间，不用钻进设置。
- **权限编辑**：选中文件或文件夹按 `p`，用 3×3 网格切换 `rwx` 权限位，支持递归应用到子项。
- **Git 状态（可选）**：开启后仓库内直接显示分支、领先 / 落后数量，文件列表里用 `M`、`A`、`D`、`R`、`??` 等标记标出改动，不另开浮窗；默认关闭，用 starship 顶栏时就不必重复统计。
- **退出回目录**：用 `--cwd-file <文件>` 启动时，退出会把聚焦目录写进文件，配合下面的 shell 函数即可自动 `cd`。
- **全屏看图**：图片文件按 `Enter` 或 `v` 打开全屏看图窗口，默认 Kitty 图形协议，也可在设置中切换为 Chafa 字符渲染。
- **压缩与解压**：支持 tar、tar.gz、tar.xz、tar.bz2、tar.zst、zip、7z 等常见格式。
- **直接进入压缩包**：按 `Enter` 把压缩包当作文件夹浏览，选中、复制、打开等操作照常可用；到根目录按 `Backspace` / `h` 返回。
- **音频格式转换**：选中音乐文件按 `A`（或菜单里的「转音频格式…」），用 `ffmpeg` 在 mp3、flac、wav、ogg、opus、m4a、aac 之间互转；转换在后台进行，界面不会卡住，完成后自动刷新列表。
- **编辑器集成**：打开文件时暂停界面并调用 `$VISUAL` 或 `$EDITOR`。
- **全屏设置**：左侧选择设置分类，右侧调整选项；修改立即生效并自动保存。
- **TOML 配置**：主题、排序、隐藏文件、元信息列、删除确认、看图协议、Starship 顶栏、Git 状态标记均可持久化。
- **Starship 顶栏（可选）**：设置里打开后，顶部标题栏换成系统里已安装的 `starship` 的输出，直接调用二进制、不引入额外库，颜色与图标原样保留；没装就自动回退默认样式。
- **Nerd Font 图标**：为常见编程语言、文档、媒体、压缩包、配置文件及特殊目录提供独立图标，并可在配置里自定义后缀、完整文件名和文件夹图标。
- **点文件收纳**：`.` 开头的文件与文件夹统一沉到每一组的最下面，并用粉紫色标出来，一眼就能分辨。

## 性能

- 文件列表只构造当前可见的行，滚动和重绘开销不随目录项总数增长。
- 默认按名称排序时延迟加载文件尺寸与时间；进入大目录不需要等待所有文件的 `stat`。
- 目录读取避免重复 `stat`，名字只小写一次并直接参与排序，减少比较期间的字符串分配。
- 时间格式化不再为每个文件 fork 一次 `date`，时区偏移只问系统一次。
- **Git 状态异步化**：进入目录先秒开列表，`git status` 交给后台线程并做去抖，连续翻目录只会查询最后一次；进入大型仓库不再卡住。
- **配置延迟落盘**：设置改动先攒在内存里，等界面空闲或退出时才写文件，按 `Esc` 关闭悬浮窗不用等磁盘。
- **多选详情异步统计**：递归统计在后台进行，弹窗立刻出现并显示「统计中…」。
- **文件夹大小后台数**：`i` 详情里的文件夹占用由一个后台小助手递归数，光标停在文件夹上时就会先预热，大目录也不会让界面停一下。
- **递归搜索后台跑**：`/` 递归搜索排队交给后台线程并做去抖，连着敲字只会扫最后一遍，结果回来才刷新列表。
- **列表手写排版**：双窗格每一行直接拼 `Span` 再一次性画进 `Paragraph`，不再每帧构造 `Table` 行，160×46 的终端一次重绘约 1.5ms。
- 压缩与音频转换工具检测结果会缓存，鼠标与滚轮事件会合并成批次处理，减少重复重绘。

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

压缩 / 解压、音频转换、看图、Git 状态等功能会调用系统里的外部工具，完整清单和安装命令见 [`doc/dependencies.md`](doc/dependencies.md)。

## 快捷键

| 按键 | 功能 |
| --- | --- |
| `↑` `↓` / `j` `k` | 上下移动 |
| `PageUp` / `PageDown` | 快速翻页 |
| `Home` / `End` | 跳到首项 / 末项 |
| `Enter` / `l` | 打开文件、进入目录或压缩包 |
| `/` | 搜索当前目录；搜索中按 `Tab` 切换为递归搜索 |
| `v` | 全屏查看图片（Kitty / Chafa 渲染） |
| `b` / `B` | 打开书签浮窗 / 收藏当前目录或选中项 |
| `Backspace` / `h` | 回到上级目录；在压缩包根目录时离开压缩包 |
| `Tab` / `←` `→` | 切换左右窗格 |
| `Space` | 选中当前项并向下移动 |
| `a` | 全选或取消全选 |
| `s` | 切换排序（名称 / 大小 / 修改时间） |
| `y` | 复制选中项路径到剪贴板 |
| `m` / 右键 | 打开操作菜单（一次显示 20 个按钮） |
| `n` / `t` | 新建文件夹 / 文件 |
| `i` | 查看详细信息（文件夹会递归统计大小）；多选时显示汇总 |
| `p` | 编辑权限位（rwx） |
| `r` | 重命名 |
| `d` | 删除 |
| `x` | 使用系统默认程序打开 |
| `e` / `E` | 解压到当前窗格 / 对面窗格 |
| `z` | 打开压缩设置 |
| `A` | 转音频格式（ffmpeg） |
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
| `.zip` / `.jar` / `.war` / `.cbz` | `unzip`，回退 `bsdtar` / `7z` / `python3` |
| `.7z` / `.rar` / `.cbr` | `7z` / `7zz` / `7za`，`.rar` 另可回退 `unrar` |
| `.gz` / `.xz` / `.bz2` / `.zst` | 对应单文件工具，回退 `bsdtar` / `7z` |

解压先在目标目录的临时文件夹里完成，成功后整体改名，失败会清掉残留；压缩包只有一个顶层文件夹时会自动去掉多余的一层，不会出现 `foo/foo/`。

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
starship = false
git_status = false
graphics = "kitty"

[browse]
show_hidden = false
dirs_first = true
sort = "name"

[actions]
confirm_delete = true

[icons]
"*.foo" = "\u{f15b}"
"README.md" = "\u{f48a}"
"src/" = "\u{f121}"

[bookmarks."默认"]
1 = "/home/flt18355/projects"

[bookmarks."项目"]
1 = "/home/flt18355/Projects/foo"
```

`[icons]` 支持三种写法：`*.后缀` 匹配扩展名，`文件名` 精确匹配整个文件，`文件夹名/` 匹配文件夹。图标值可以直接写 Nerd Font 字符，也可以写 `\u{f48a}` 这样的码点。

书签会随 `[bookmarks."分类名"]` 自动保存，键是序号，值是绝对路径；旧的扁平 `[bookmarks]` 格式仍然兼容。

`sort` 可选 `name`、`name_desc`、`size`、`modified`。主题按顺序为摩卡、玛奇朵、法式烘焙、拿铁、紫糖。

`starship` 与 `git_status` 默认都是 `false`：前者把顶栏交给本机 starship，后者控制窗格标题分支与列表里的 git 改动标记。

编辑器通过环境变量选择：

```bash
export VISUAL=nvim
export EDITOR=vim
```

如果两者都没有设置，会回退到 `vi`。

## 退出后自动 cd

完整说明见 [`doc/cwd-file.md`](doc/cwd-file.md)。

程序本身不能修改父 shell 的当前目录，推荐用一个小函数包一层：

```bash
67() {
  local file="${TMPDIR:-/tmp}/67-cwd.$$"
  command 67 --cwd-file "$file" "$@"
  local dir
  dir="$(cat "$file" 2>/dev/null)"
  rm -f "$file"
  [ -n "$dir" ] && cd "$dir"
}
```

之后直接运行 `67`，退出时会回到最后聚焦的目录；如果退出时正在浏览压缩包，会回到压缩包所在的目录。

fish 的函数名不能以数字开头，仓库里准备了 [`shell/67.fish`](shell/67.fish)，函数叫 `f67`：

```fish
ln -sf ~/Daily/projects/67/shell/67.fish ~/.config/fish/functions/f67.fish
f67 ~/Downloads ~/Documents
```

退出后自动 `cd` 到聚焦目录，细节见 [`doc/cwd-file.md`](doc/cwd-file.md)。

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
- `src/media.rs`：音频格式转换（ffmpeg）

## 版本

当前版本：`v0.0.0-a3`

本次更新重点是「悬浮窗按 `Esc` 立刻消失」与「大仓库秒开」：配置落盘改成延迟写入、时间格式化去掉每个文件一次的子进程、Git 状态搬到后台线程并去抖，同时新增音频格式转换与点文件沉底显示。
