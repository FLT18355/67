# 67 · fish 小帮手喵~
# 函数名不能写成 67（数字开头不是合法的函数名），所以叫 f67，
# 打开文件管理器，退出后自动 cd 到最后聚焦的那个窗格目录。

function f67 --description '打开 67 双窗格文件管理器，退出后 cd 到聚焦目录'
    # 每个 shell 一份临时文件，多个终端同时开 67 也不会打架喵~
    set -l marker (mktemp -t 67-cwd.XXXXXX)

    command 67 --cwd-file $marker $argv
    set -l status_code $status

    set -l target (cat $marker 2>/dev/null | string collect)
    rm -f $marker

    # 只有目录还好好活着才 cd，避免跳进不存在的路径喵~
    if test -n "$target"; and test -d "$target"
        cd $target
    end

    return $status_code
end
