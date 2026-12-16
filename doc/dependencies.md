# 系统依赖喵~

67 本身只需要 Rust 标准库和内置终端界面，很多功能会调用系统里现成的小工具来完成。这里把用到的外部依赖按功能整理出来，按需安装就可以啦~

## 构建依赖

| 工具 | 说明 |
| --- | --- |
| Rust 工具链（2024 edition） | 编译项目，需要 `cargo` 和 `rustc` |
| C 链接器 / `cc` | Rust 链接可执行文件时使用（通常随构建工具一起安装） |

## 运行依赖

| 工具 | 用在哪里 | 必需性 |
| --- | --- | --- |
| `sh` | 打开编辑器时通过 `sh -c` 执行 `$VISUAL` / `$EDITOR` / `vi` | 必需 |
| `date`（coreutils） | 只调用一次获取本地时区偏移，用来格式化文件时间 | 建议保留（缺失时按 UTC 显示） |
| `$VISUAL` / `$EDITOR` 或 `vi` | 按 `Enter` 打开文本文件时编辑 | 编辑文件时需要 |

## 压缩与解压

压缩包功能通过命令行工具调用，**装哪个用哪个**。缺少某个格式的工具时，界面会提示不可用并跳过。

| 格式 | 需要的工具（任意一个组合） |
| --- | --- |
| `.tar` | `tar` |
| `.tar.gz` / `.tgz` | `tar` + `gzip`（`pigz` 可替代 `gzip`） |
| `.tar.bz2` / `.tbz2` | `tar` + `bzip2` |
| `.tar.xz` / `.txz` | `tar` + `xz` |
| `.tar.zst` | `tar` + `zstd` |
| `.zip` / `.jar` / `.war` / `.cbz` | 解压：`unzip`，回退 `bsdtar`、`7z` / `7zz` / `7za`、`python3`；压缩：`zip` |
| `.7z` | `7z` / `7zz` / `7za`（Arch 上对应 `7zip` 包） |
| `.rar` / `.cbr` | `7z` / `7zz` / `7za`，回退 `unrar`、`bsdtar` |
| `.gz` | `gzip` 或 `pigz`，回退 `bsdtar`、`7z` |
| `.xz` | `xz`，回退 `bsdtar`、`7z` |
| `.bz2` | `bzip2`，回退 `bsdtar`、`7z` |
| `.zst` | `zstd`，回退 `bsdtar`、`7z` |

压缩（打包）需要的工具：

- `tar`：生成 `.tar`、`.tar.gz`、`.tar.xz`、`.tar.bz2`、`.tar.zst`（其中 `.tar.zst` 还需要 `zstd`）
- `zip`：生成 `.zip`
- `7z` 或 `7zz`：生成 `.7z`

> 小提示：`bsdtar` 来自 libarchive，一个工具就能兜底不少格式喵~

## 音频格式转换

| 工具 | 用在哪里 |
| --- | --- |
| `ffmpeg` | 在 mp3、flac、wav、ogg、opus、m4a、aac 之间互相转换（菜单里的「转音频格式…」或按 `A`） |

没有安装 `ffmpeg` 时，这项功能会提示不可用，不影响其它操作。

## 图片查看

| 工具 | 用在哪里 |
| --- | --- |
| `kitten`（Kitty CLI）或 `kitty` | 默认的 Kitty 图形协议看图（`kitten icat` / `kitty +kitten icat`） |
| `chafa` | 字符画模式的看图（`--format symbols`）；也充当 Kitty 模式的后备渲染器 |

「Kitty」模式下会依次尝试 `kitten` → `kitty` → `chafa`；设置里切成 Chafa 模式则只使用 `chafa`。

## 其它功能

| 工具 | 用在哪里 |
| --- | --- |
| `git` | 在仓库目录里显示当前分支、领先 / 落后数量和文件的 Git 状态标记 |
| `xdg-open` | 按 `x` 使用系统默认程序打开选中项 |
| `tar`、`unzip` 等 | 直接进入压缩包浏览时也会用到对应的解压工具 |

## 按平台安装

Arch Linux（包括 Termux Proot 里的 Arch）：

```bash
sudo pacman -S --needed \
  rust base-devel tar gzip bzip2 xz zstd unzip zip 7zip unrar \
  ffmpeg chafa kitty git xdg-utils neovim
```

Debian / Ubuntu：

```bash
sudo apt install -y \
  rustc cargo build-essential tar gzip bzip2 xz-utils zstd unzip zip \
  p7zip-full unrar-free ffmpeg chafa kitty git xdg-utils neovim
```

Termux 原生环境（Proot 之外）：

```bash
pkg install -y rust binutils tar gzip bzip2 xz-utils zstd unzip zip \
  p7zip ffmpeg chafa git neovim
```

> Kitty 图形协议看图只有在支持 Kitty 图形协议的终端里才能真正显示图像，普通终端里请使用 Chafa 字符模式或 `kitten icat` 支持的环境喵~
