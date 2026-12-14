// 67 的入口喵~ 把终端切换成双窗格小抽屉，再乖乖还原
mod actions;
mod archive;
mod archive_actions;
mod dialogs;
mod fsx;
mod keys;
mod mouse;
mod overlays;
mod popups;
mod settings_actions;
mod settings_view;
mod state;
mod theme;
mod ui;

use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event, KeyEventKind, MouseEventKind,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, SetTitle, disable_raw_mode, enable_raw_mode,
};
use state::VERSION;
use std::env;
use std::io::{self, Stdout};
use std::path::{Path, PathBuf};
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
        let mut terminal = Terminal::new(backend)?;
        terminal.clear()?;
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
        self.terminal.clear()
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
    for arg in env::args_os().skip(1) {
        match arg.to_string_lossy().as_ref() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "-V" | "--version" => {
                println!("67 {VERSION}");
                return;
            }
            _ => dirs.push(absolute(&PathBuf::from(arg))),
        }
    }
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let left = dirs.first().cloned().unwrap_or(cwd);
    let right = dirs.get(1).cloned().unwrap_or_else(|| default_right(&left));
    if let Err(err) = run(left, right) {
        eprintln!("67 摔了一跤喵：{err}");
        std::process::exit(1);
    }
}

fn run(left: PathBuf, right: PathBuf) -> io::Result<()> {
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
        if event::poll(Duration::from_millis(200))? {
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
        if app.tick() {
            dirty = true;
        }
    }
    app.save_config();
    drop(app);
    drop(tui);
    Ok(())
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
         67 [左目录] [右目录]\n\n\
         按键:\n  \
         ↑↓/jk      浏览\n  \
         Enter/l    用编辑器打开 / 进入文件夹\n  \
         Backspace/h 回到上级目录\n  \
         Tab/←→     切换左右窗格\n  \
         Space      选中并向下移动\n  \
         a          全选 / 全不选\n  \
         m/右键     居中操作菜单（复制、移动、解压、压缩…）\n  \
         n / t      批量新建文件夹 / 文件（逗号分隔）\n  \
         r          重命名\n  \
         d          删除\n  \
         x          用系统程序打开\n  \
         i          单个文件 / 文件夹的详细信息\n  \
         e / E      解压到当前 / 对面窗格\n  \
         z          打开压缩设置（tar / zip / 7z 等）\n  \
         F2/,       全屏双栏设置\n  \
         F5         刷新\n  \
         ?          帮助\n  \
         q/Ctrl+c   退出\n\n\
         鼠标/触屏：单击选择，双击打开，滚轮浏览。"
    );
}
