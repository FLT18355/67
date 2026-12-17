# `--cwd-file`：退出时记录最后聚焦的目录

## 它是什么

`67` 运行在自己的进程里，进程无法修改父 shell 的当前目录，所以不能直接让终端“退出后 cd 到某处”。

`--cwd-file <文件>` 的做法是：

1. 正常打开文件管理器；
2. 退出时（按 `q`）把**最后聚焦窗格正在浏览的目录**写进你指定的文件，一行纯文本；
3. 退出码仍然是 0。

剩下的 `cd` 交给 shell 函数完成。

```text
67 --cwd-file /tmp/67-cwd ~/projects /tmp
# 退出后 /tmp/67-cwd 内容示例：
/home/flt18355/projects
```

`--cd-file` 是同一个选项的别名，也支持 `--cwd-file=路径` 的写法。

## 写出的到底是哪个目录

- 左窗格聚焦：写左窗格当前目录。
- 右窗格聚焦：写右窗格当前目录。
- 正在浏览压缩包：写压缩包文件所在的目录（不会写临时解压目录）。
- 正在看某个文件的详情、搜索、书签、设置：仍写该窗格当前目录。
- 如果写入失败（比如文件路径不可写），不会影响退出，只是不会生成文件。

## 推荐配置：bash / zsh

把下面函数写进 `~/.bashrc` 或 `~/.zshrc`：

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

之后直接运行：

```bash
67
```

退出时会自动回到最后聚焦的目录；如果退出时正在浏览压缩包，则回到压缩包所在目录。

函数里的 `$$` 是当前 shell 的 PID，避免多个终端同时运行 `67` 时互相覆盖。

## fish

fish 的函数名不能以数字开头（`function 67` 会直接报错），所以仓库里给了一个叫 `f67` 的小帮手：

[`shell/67.fish`](../shell/67.fish)

```fish
function f67 --description '打开 67 双窗格文件管理器，退出后 cd 到聚焦目录'
    set -l marker (mktemp -t 67-cwd.XXXXXX)
    command 67 --cwd-file $marker $argv
    set -l status_code $status
    set -l target (cat $marker 2>/dev/null | string collect)
    rm -f $marker
    if test -n "$target"; and test -d "$target"
        cd $target
    end
    return $status_code
end
```

安装（任选一种）：

```fish
# 软链接，跟着仓库一起更新喵~
ln -sf ~/Daily/projects/67/shell/67.fish ~/.config/fish/functions/f67.fish
```

```fish
# 或者直接抄一份
cp shell/67.fish ~/.config/fish/functions/f67.fish
```

之后在 fish 里：

```fish
f67            # 打开左右两个窗格
f67 ~/Downloads ~/Documents   # 也可以指定起始目录
```

退出时就会 `cd` 到最后聚焦的目录；如果退出时正在浏览压缩包，则回到压缩包所在的目录。

## 不想用函数时

也可以只写文件，再用其他脚本读取：

```bash
67 --cwd-file /tmp/67-last-dir
cd "$(cat /tmp/67-last-dir)"
```

或者让状态栏、启动器读取 `/tmp/67-last-dir`，实现“上次目录”功能。

## 注意

- 文件内容带一个结尾换行，`$(cat ...)` 会自动去掉。
- 路径中包含换行符时会按原样写入，这种目录极少见。
- 退出时如果聚焦目录被删除，仍会写入原路径；shell 的 `cd` 会失败，函数里的 `[ -n "$dir" ]` 只判断非空。
- 该选项只负责记录路径，不会修改 `67` 的任何配置；书签、图标等配置仍在 `~/.config/67/config.toml`。
