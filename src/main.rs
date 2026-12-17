// 67 的入口喵~ 把终端切换成双窗格小抽屉，再乖乖还原
mod actions;
mod archive;
mod archive_actions;
mod batch;
mod dialogs;
mod fsx;
mod keys;
mod media;
mod mouse;
mod overlays;
mod popups;
mod settings_actions;
mod settings_view;
mod starship;
mod state;
mod theme;
mod ui;

use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::cursor::{Hide, MoveTo, Show};
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event, KeyEventKind, MouseEventKind,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, SetTitle, disable_raw_mode,
    enable_raw_mode,
};
use state::{GraphicsMode, VERSION};
use std::env;
use std::io::{self, Stdout, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

struct Tui {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl Tui {
    fn start() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(
            stdout,
            EnterAlternateScreen,
            EnableMouseCapture,
            EnableBracketedPaste,
            SetTitle("67 · 双窗格文件管理器")
        )?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)?;
        Ok(Self { terminal })
    }

    fn suspend(&mut self) -> io::Result<()> {
        disable_raw_mode()?;
        execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture,
            DisableBracketedPaste
        )?;
        self.terminal.show_cursor()
    }

    fn resume(&mut self) -> io::Result<()> {
        enable_raw_mode()?;
        execute!(
            self.terminal.backend_mut(),
            EnterAlternateScreen,
            EnableMouseCapture,
            EnableBracketedPaste
        )?;
        // 重新进入备用屏后 ratatui 还记着旧画面，必须清空缓存再整屏重画喵~
        self.terminal.clear()?;
        Ok(())
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture,
            DisableBracketedPaste
        );
        let _ = self.terminal.show_cursor();
    }
}

fn main() {
    let mut dirs = Vec::new();
    let mut cwd_file = None;
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let text = arg.to_string_lossy().into_owned();
        match text.as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "-V" | "--version" => {
                println!("67 {VERSION}");
                return;
            }
            "--cwd-file" | "--cd-file" => {
                match args.next() {
                    Some(path) => cwd_file = Some(PathBuf::from(path)),
                    None => {
                        eprintln!("--cwd-file 需要一个文件路径喵");
                        std::process::exit(2);
                    }
                }
            }
            _ if text.starts_with("--cwd-file=") || text.starts_with("--cd-file=") => {
                let path = text.split_once('=').map(|(_, value)| value).unwrap_or("");
                cwd_file = Some(PathBuf::from(path));
            }
            _ => dirs.push(absolute(&PathBuf::from(arg))),
        }
    }
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let left = dirs.first().cloned().unwrap_or(cwd);
    let right = dirs.get(1).cloned().unwrap_or_else(|| default_right(&left));
    if let Err(err) = run(left, right, cwd_file) {
        eprintln!("67 摔了一跤喵：{err}");
        std::process::exit(1);
    }
}

fn run(left: PathBuf, right: PathBuf, cwd_file: Option<PathBuf>) -> io::Result<()> {
    let mut tui = Tui::start()?;
    let mut app = state::App::new(left, right);
    let mut dirty = true;
    loop {
        if dirty {
            tui.terminal.draw(|frame| ui::draw(frame, &mut app))?;
            dirty = false;
        }
        if app.quit {
            break;
        }
        let mut idle = true;
        // 稍微短一点的等待，后台小助手的成果能快点贴上来喵~
        if event::poll(Duration::from_millis(60))? {
            idle = false;
            let mut batch = 0;
            loop {
                match event::read()? {
                    Event::Key(key) if key.kind != KeyEventKind::Release => {
                        app.on_key(key);
                        dirty = true;
                    }
                    Event::Mouse(mouse)
                        if matches!(
                            mouse.kind,
                            MouseEventKind::Down(_)
                                | MouseEventKind::ScrollUp
                                | MouseEventKind::ScrollDown
                        ) =>
                    {
                        app.on_mouse(mouse);
                        dirty = true;
                    }
                    Event::Paste(text) => {
                        app.on_paste(&text);
                        dirty = true;
                    }
                    Event::Resize(_, _) => dirty = true,
                    _ => {}
                }
                batch += 1;
                if app.quit || batch >= 64 || !event::poll(Duration::ZERO)? {
                    break;
                }
            }
        }
        // 后台小助手有话说就顺手收下喵~
        if app.poll_git() {
            dirty = true;
        }
        if app.poll_convert() {
            dirty = true;
        }
        if app.poll_summary() {
            dirty = true;
        }
        // 后台数文件夹大小的小助手交作业啦喵~
        if app.poll_dir_sizes() {
            dirty = true;
        }
        // 递归搜索有结果了也攥过来喵~
        if app.poll_search() {
            dirty = true;
        }
        // starship 顶栏画好新的一行就换上去喵~
        if app.starship.poll() {
            dirty = true;
        }
        if let Some(path) = app.editor.take() {
            tui.suspend()?;
            let result = run_editor(&path);
            tui.resume()?;
            app.reload_all();
            match result {
                Ok(status) if status.success() => app.set_ok("编辑器关好啦喵~"),
                Ok(status) => app.set_err(format!("编辑器退出状态：{status}")),
                Err(err) => app.set_err(format!("叫不出编辑器喵：{err}")),
            }
            dirty = true;
        }
        if let Some(path) = app.viewer.take() {
            tui.suspend()?;
            let result = run_viewer(&path, app.settings.graphics);
            tui.resume()?;
            if let Err(err) = result {
                app.set_err(format!("看图窗口摔了一跤喵：{err}"));
            }
            dirty = true;
        }
        if app.tick() {
            dirty = true;
        }
        // 没事干的时候才去写配置，按键就不用等磁盘啦喵~
        if idle {
            app.flush_config();
        }
    }
    app.save_config();
    app.flush_config();
    if let Some(path) = &cwd_file {
        let dir = app.exit_dir();
        let _ = std::fs::write(path, format!("{}\n", dir.to_string_lossy()));
    }
    drop(app);
    drop(tui);
    Ok(())
}

fn run_viewer(path: &Path, mode: GraphicsMode) -> io::Result<()> {
    enable_raw_mode()?;
    let result = draw_viewer(path, mode);
    let mut out = io::stdout();
    // 先把 Kitty 图形删掉再离开备用屏，免得图片残留在主界面上喵~
    let _ = write!(out, "\x1b_Ga=d\x1b\\");
    let _ = out.flush();
    let _ = execute!(out, Clear(ClearType::All), Show, LeaveAlternateScreen);
    let _ = disable_raw_mode();
    result
}

fn draw_viewer(path: &Path, mode: GraphicsMode) -> io::Result<()> {
    let mut out = io::stdout();
    let (width, height) = ratatui::crossterm::terminal::size()?;
    execute!(out, EnterAlternateScreen, Clear(ClearType::All), MoveTo(0, 0), Hide)?;
    // 上一次看图如果异常退出，Kitty 图形可能还挂着，先进来清一遍喵~
    write!(out, "\x1b_Ga=d\x1b\\")?;
    let name = fsx::clean(&path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default());
    let limit = width.saturating_sub(28) as usize;
    let shown = if name.chars().count() > limit && limit > 1 {
        let mut short: String = name.chars().take(limit - 1).collect();
        short.push('…');
        short
    } else {
        name
    };
    write!(
        out,
        "\x1b[1;38;2;203;166;247m\u{f03e}  67 看图\x1b[0m\x1b[38;2;205;214;244m  {}\x1b[0m\r\n",
        shown
    )?;
    execute!(out, MoveTo(1, 1))?;
    write!(
        out,
        "\x1b[38;2;69;71;90m{}\x1b[0m",
        "─".repeat(width.saturating_sub(2) as usize)
    )?;
    out.flush()?;
    let cols = width.saturating_sub(4).max(8);
    let rows = height.saturating_sub(6).max(4);
    execute!(out, MoveTo(2, 3))?;
    let (protocol, ok) = render_image(path, mode, cols, rows);
    execute!(out, MoveTo(1, height.saturating_sub(2)))?;
    let hint = if ok {
        format!("  {protocol} · 任意键返回喵~")
    } else {
        format!("  {protocol} · 渲染没成功，换一个协议试试喵")
    };
    write!(out, "\x1b[38;2;127;132;156m{hint}\x1b[0m")?;
    out.flush()?;
    loop {
        if matches!(event::read()?, Event::Key(_)) {
            break;
        }
    }
    Ok(())
}

fn render_image(path: &Path, mode: GraphicsMode, cols: u16, rows: u16) -> (&'static str, bool) {
    let size = format!("{cols}x{rows}");
    match mode {
        GraphicsMode::Kitty => {
            if archive::tool_exists("kitten") {
                let status = Command::new("kitten")
                    .args(["icat", "--"])
                    .arg(path)
                    .stdin(Stdio::null())
                    .status();
                if status.is_ok_and(|status| status.success()) {
                    return ("Kitty", true);
                }
            }
            if archive::tool_exists("kitty") {
                let status = Command::new("kitty")
                    .args(["+kitten", "icat", "--"])
                    .arg(path)
                    .stdin(Stdio::null())
                    .status();
                if status.is_ok_and(|status| status.success()) {
                    return ("Kitty", true);
                }
            }
            if archive::tool_exists("chafa") {
                let status = Command::new("chafa")
                    .args(["--format", "kitty", "--animate", "off", "--size", &size, "--"])
                    .arg(path)
                    .status();
                if status.is_ok_and(|status| status.success()) {
                    return ("Kitty", true);
                }
            }
            ("Kitty", false)
        }
        GraphicsMode::Chafa => {
            let status = Command::new("chafa")
                .args(["--format", "symbols", "--colors", "256", "--animate", "off", "--size", &size, "--"])
                .arg(path)
                .status();
            ("Chafa", status.is_ok_and(|status| status.success()))
        }
    }
}

fn run_editor(path: &Path) -> io::Result<std::process::ExitStatus> {
    std::process::Command::new("sh")
        .arg("-c")
        .arg("exec ${VISUAL:-${EDITOR:-vi}} \"$1\"")
        .arg("67")
        .arg(path)
        .status()
}

fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir().map(|cwd| cwd.join(path)).unwrap_or_else(|_| path.to_path_buf())
    }
}

fn default_right(left: &Path) -> PathBuf {
    if let Some(home) = env::var_os("HOME") {
        let home = PathBuf::from(home);
        if home != left {
            return home;
        }
    }
    left.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("/"))
}

fn print_help() {
    println!(
        "67 {VERSION} · 双窗格文件管理器\n\
         双窗格终端文件管理器，需要支持 Nerd Font 的终端喵~\n\n\
         用法:\n  \
         67 [左目录] [右目录]\n  \
         67 --cwd-file <文件> [左目录] [右目录]\n\n\
         退出时把聚焦目录写进 --cwd-file 指定的文件，方便 shell 函数自动 cd。\n\n\
         按键:\n  \
         ↑↓/jk      浏览\n  \
         Enter/l    打开文件 / 进入文件夹 / 进入压缩包 / 看图\n  \
         v          全屏看图（Kitty / Chafa 渲染）\n  \
         b / B      打开书签 / 收藏当前目录或选中项\n  \
         p          编辑权限位（rwx）\n  \
         /          搜索当前目录（Tab 切换递归）\n  \
         Backspace/h 回到上级目录 / 离开压缩包\n  \
         Tab/←→     切换左右窗格\n  \
         Space      选中并向下移动\n  \
         a          全选 / 全不选\n  \
         s          切换排序（名称 / 大小 / 修改时间）\n  \
         y          复制选中项路径（Termux / wl-copy / OSC 52）\n  \
         m/右键     居中操作菜单（一次显示 20 个按钮）\n  \
         n / t      批量新建文件夹 / 文件（逗号分隔）\n  \
         r          重命名\n  \
         R          批量重命名（{{n}} {{20}} {{name}} {{ext}} {{count}}）\n  \
         d          删除\n  \
         x          用系统程序打开\n  \
         i          详细信息（文件夹会递归统计总大小）\n  \
         e / E      解压到当前 / 对面窗格\n  \
         z          打开压缩设置（tar / zip / 7z 等）\n  \
         A          转音频格式（需要 ffmpeg）\n  \
         F2/,       全屏双栏设置\n  \
         F5         刷新\n  \
         ?          帮助\n  \
         q/Ctrl+c   退出\n\n\
         鼠标/触屏：单击选择，双击打开，滚轮浏览。"
    );
}
