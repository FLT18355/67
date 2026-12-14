// 菜单、编辑器、搬运和删除的核心爪子喵~
use crate::archive;
use crate::fsx;
use crate::state::*;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

impl App {
    pub fn open_menu(&mut self) {
        let pane = &self.panes[self.active];
        let selected = pane.selected_paths();
        let count = if selected.is_empty() {
            usize::from(pane.current().is_some())
        } else {
            selected.len()
        };
        let single = count == 1;
        let targets = if selected.is_empty() {
            pane.current().map(|e| vec![e.path.clone()]).unwrap_or_default()
        } else {
            selected
        };
        let single_is_file = single && targets.first().is_some_and(|path| !path.is_dir());
        let has_archive = targets.iter().any(|path| archive::is_archive(path));
        let has = count > 0;
        let entries = vec![
            MenuEntry { action: MenuAction::Open, enabled: single_is_file },
            MenuEntry { action: MenuAction::New, enabled: true },
            MenuEntry { action: MenuAction::SystemOpen, enabled: single },
            MenuEntry { action: MenuAction::ExtractHere, enabled: has_archive },
            MenuEntry { action: MenuAction::Detail, enabled: single },
            MenuEntry { action: MenuAction::ExtractOther, enabled: has_archive },
            MenuEntry { action: MenuAction::Rename, enabled: single },
            MenuEntry { action: MenuAction::Compress, enabled: has },
            MenuEntry { action: MenuAction::Copy, enabled: has },
            MenuEntry { action: MenuAction::Parent, enabled: true },
            MenuEntry { action: MenuAction::Move, enabled: has },
            MenuEntry { action: MenuAction::Refresh, enabled: true },
            MenuEntry { action: MenuAction::Delete, enabled: has },
            MenuEntry { action: MenuAction::Settings, enabled: true },
            MenuEntry { action: MenuAction::SelectAll, enabled: has },
            MenuEntry { action: MenuAction::Quit, enabled: true },
        ];
        let cursor = entries
            .iter()
            .position(|entry| entry.enabled)
            .unwrap_or(0);
        self.modal = Modal::Menu(Menu { cursor, entries });
    }

    pub fn menu_vertical(&mut self, delta: isize) {
        if let Modal::Menu(menu) = &mut self.modal {
            if menu.entries.is_empty() {
                return;
            }
            let rows = menu.rows() as isize;
            let col = menu.column();
            let row = (menu.row() as isize + delta).rem_euclid(rows);
            let mut index = row as usize * Menu::COLUMNS + col;
            if index >= menu.entries.len() {
                index = menu.entries.len() - 1;
            }
            menu.cursor = index;
        }
    }

    pub fn menu_horizontal(&mut self, delta: isize) {
        if let Modal::Menu(menu) = &mut self.modal {
            if menu.entries.is_empty() {
                return;
            }
            let col = (menu.column() as isize + delta).rem_euclid(Menu::COLUMNS as isize);
            let index = menu.row() * Menu::COLUMNS + col as usize;
            if index < menu.entries.len() {
                menu.cursor = index;
            }
        }
    }

    pub fn activate_menu(&mut self) {
        let action = match &self.modal {
            Modal::Menu(menu) => menu
                .entries
                .get(menu.cursor)
                .filter(|entry| entry.enabled)
                .map(|entry| entry.action),
            _ => None,
        };
        if let Some(action) = action {
            self.modal = Modal::None;
            self.execute(action);
        }
    }

    pub fn menu_hotkey(&mut self, key: &str) -> bool {
        let action = match &self.modal {
            Modal::Menu(menu) => menu
                .entries
                .iter()
                .find(|entry| entry.enabled && entry.action.key() == key)
                .map(|entry| entry.action),
            _ => None,
        };
        if let Some(action) = action {
            self.modal = Modal::None;
            self.execute(action);
            true
        } else {
            false
        }
    }

    pub fn execute(&mut self, action: MenuAction) {
        match action {
            MenuAction::Open => self.open_current(),
            MenuAction::SystemOpen => self.system_open(),
            MenuAction::Detail => self.open_info(),
            MenuAction::Copy => self.start_transfer(TransferOp::Copy),
            MenuAction::Move => self.start_transfer(TransferOp::Move),
            MenuAction::Rename => self.rename_input(),
            MenuAction::Delete => self.delete_request(),
            MenuAction::New => self.open_create(true),
            MenuAction::ExtractHere => self.extract_selected(false),
            MenuAction::ExtractOther => self.extract_selected(true),
            MenuAction::Compress => self.open_compress(),
            MenuAction::Parent => self.go_parent(),
            MenuAction::SelectAll => self.select_all(),
            MenuAction::Refresh => {
                self.reload_all();
                self.set_ok("两个窗格都刷新好啦喵~");
            }
            MenuAction::Settings => self.open_settings(),
            MenuAction::Quit => self.quit = true,
        }
    }

    pub fn open_current(&mut self) {
        let Some(entry) = self.panes[self.active].current() else {
            self.set_err("这里空空的，没有可以打开的东西喵");
            return;
        };
        let path = entry.path.clone();
        if entry.is_dir {
            self.enter_dir(self.active, path);
        } else {
            self.editor = Some(path);
            self.set_ok("正在叫出编辑器喵~");
        }
    }

    pub fn system_open(&mut self) {
        let Some(path) = self.single_target() else {
            self.set_err("一次让系统打开一个东西就好啦喵");
            return;
        };
        match Command::new("xdg-open")
            .arg(&path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(_) => {
                let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                self.set_ok(format!("把 {} 交给系统啦喵~", fsx::clean(&name)));
            }
            Err(err) => self.set_err(format!("系统打不开它喵：{err}")),
        }
    }

    pub fn enter_dir(&mut self, index: usize, path: PathBuf) {
        let pane = &mut self.panes[index];
        pane.path = path;
        pane.selected.clear();
        pane.cursor = 0;
        pane.offset = 0;
        self.refresh(index);
        self.active = index;
    }

    pub fn go_parent(&mut self) {
        let index = self.active;
        let old = self.panes[index].path.clone();
        let Some(parent) = old.parent() else {
            self.set_ok("已经在最顶上啦喵~");
            return;
        };
        let pane = &mut self.panes[index];
        pane.path = parent.to_path_buf();
        pane.selected.clear();
        pane.offset = 0;
        self.refresh(index);
        if let Some(pos) = self.panes[index].entries.iter().position(|e| e.path == old) {
            self.panes[index].set_cursor(pos);
        }
    }

    pub fn open_create(&mut self, dir: bool) {
        self.modal = Modal::Input(Input::new(InputKind::Create { dir }, ""));
    }

    pub fn open_info(&mut self) {
        let Some(path) = self.single_target() else {
            self.set_err("一次只看一个东西的详情喵");
            return;
        };
        match fsx::info(&path) {
            Ok(info) => self.modal = Modal::Info(InfoModal { path, scroll: 0, info: Some(info), error: None }),
            Err(err) => self.modal = Modal::Info(InfoModal {
                path,
                scroll: 0,
                info: None,
                error: Some(format!("读不到详情喵：{err}")),
            }),
        }
    }

    pub fn open_compress(&mut self) {
        let sources = self.targets();
        if sources.is_empty() {
            self.set_err("没有选中任何东西喵");
            return;
        }
        let stem = archive::suggested_stem(&sources);
        let chars: Vec<char> = stem.chars().collect();
        self.modal = Modal::Compress(CompressModal {
            sources,
            base: self.panes[self.active].path.clone(),
            cursor: chars.len(),
            chars,
            format: archive::CompressFormat::TarGz,
            error: None,
        });
    }

    pub fn rename_input(&mut self) {
        let Some(path) = self.single_target() else {
            self.set_err("一次只能给一个东西改名字喵");
            return;
        };
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.modal = Modal::Input(Input::new(InputKind::Rename(path), &name));
    }

    pub fn delete_request(&mut self) {
        let paths = self.targets();
        if paths.is_empty() {
            self.set_err("没有选中任何东西喵");
            return;
        }
        if self.settings.confirm_delete {
            self.modal = Modal::Confirm(Confirm { paths, yes: false });
        } else {
            self.delete_paths(&paths);
        }
    }

    pub fn delete_apply(&mut self, yes: bool) {
        let modal = std::mem::replace(&mut self.modal, Modal::None);
        if let Modal::Confirm(confirm) = modal {
            if yes {
                self.delete_paths(&confirm.paths);
            } else {
                self.set_ok("那就先留着喵~");
            }
        }
    }

    fn delete_paths(&mut self, paths: &[PathBuf]) {
        let mut done = 0;
        let mut failed = 0;
        let mut last = String::new();
        for path in paths {
            match fsx::remove_path(path) {
                Ok(()) => done += 1,
                Err(err) => {
                    failed += 1;
                    last = format!("{}: {err}", fsx::clean(&path.to_string_lossy()));
                }
            }
        }
        self.reload_all();
        if failed == 0 {
            self.set_ok(format!("喵~ 删掉了 {done} 个东西"));
        } else {
            self.set_err(format!("{done} 个删掉了，{failed} 个不听话：{last}"));
        }
    }

    pub fn start_transfer(&mut self, op: TransferOp) {
        let sources = self.targets();
        if sources.is_empty() {
            self.set_err("没有选中任何东西喵");
            return;
        }
        let dest = self.panes[self.other()].path.clone();
        let here = &self.panes[self.active].path;
        if same_dir(here, &dest) {
            self.set_err("两个窗格在同一个目录，先让一边换个地方吧喵");
            return;
        }
        for src in &sources {
            if src.is_dir() && (dest.starts_with(src) || dest.canonicalize().ok().is_some_and(|d| src.canonicalize().ok().is_some_and(|s| d.starts_with(s)))) {
                self.set_err("不能把文件夹搬进它自己里面喵");
                return;
            }
        }
        let conflicts = sources
            .iter()
            .filter(|src| src.file_name().is_some_and(|name| fsx::lexists(&dest.join(name))))
            .count();
        if conflicts > 0 {
            self.modal = Modal::Conflict(Conflict { op, sources, dest, cursor: 0 });
        } else {
            self.apply_transfer(op, &sources, &dest, 0);
        }
    }

    pub fn conflict_apply(&mut self, choice: usize) {
        let modal = std::mem::replace(&mut self.modal, Modal::None);
        if let Modal::Conflict(conflict) = modal {
            if choice >= 3 {
                self.set_ok("好哒，这次先不动喵~");
                return;
            }
            self.apply_transfer(conflict.op, &conflict.sources, &conflict.dest, choice);
        }
    }

    fn apply_transfer(&mut self, op: TransferOp, sources: &[PathBuf], dest: &Path, choice: usize) {
        let mut done = 0;
        let mut skipped = 0;
        let mut failed = 0;
        let mut last = String::new();
        for src in sources {
            let Some(name) = src.file_name() else { continue };
            let mut target = dest.join(name);
            if fsx::lexists(&target) {
                match choice {
                    0 => {
                        skipped += 1;
                        continue;
                    }
                    2 => target = fsx::unique_path(&target),
                    _ => {}
                }
            }
            let result = match op {
                TransferOp::Copy => fsx::copy_path(src, &target, true),
                TransferOp::Move => fsx::move_path(src, &target, true),
            };
            match result {
                Ok(()) => done += 1,
                Err(err) => {
                    failed += 1;
                    last = format!("{}: {err}", fsx::clean(&name.to_string_lossy()));
                }
            }
        }
        self.reload_all();
        if op == TransferOp::Move {
            self.panes[self.active].selected.clear();
        }
        let verb = if op == TransferOp::Move { "搬走" } else { "复制" };
        let mut msg = format!("喵~ {verb}了 {done} 个");
        if skipped > 0 {
            msg.push_str(&format!("，跳过 {skipped} 个同名的"));
        }
        if failed == 0 {
            self.set_ok(msg);
        } else {
            self.set_err(format!("{msg}，{failed} 个失败：{last}"));
        }
    }
}
