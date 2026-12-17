// 双栏设置和输入框的动作喵~ 左看类别，右改值
use crate::state::*;
use crate::theme;

impl App {
    pub fn open_settings(&mut self) {
        self.modal = Modal::Settings(SettingsModal::default());
    }

    pub fn close_settings(&mut self) {
        self.save_config();
        self.modal = Modal::None;
        self.set_ok("设置收好啦喵~");
    }

    pub fn settings_move(&mut self, delta: isize) {
        let Modal::Settings(modal) = &mut self.modal else { return };
        match modal.focus {
            SettingsFocus::Categories => {
                modal.category = (modal.category as isize + delta)
                    .rem_euclid(SETTINGS_CATEGORIES as isize) as usize;
                modal.option = 0;
            }
            SettingsFocus::Options => {
                let count = settings_option_count(modal.category);
                if count > 0 {
                    modal.option = (modal.option as isize + delta).rem_euclid(count as isize) as usize;
                }
            }
        }
    }

    pub fn settings_focus_options(&mut self) {
        if let Modal::Settings(modal) = &mut self.modal {
            if settings_option_count(modal.category) > 0 {
                modal.focus = SettingsFocus::Options;
                modal.option = modal.option.min(settings_option_count(modal.category) - 1);
            }
        }
    }

    pub fn settings_focus_categories(&mut self) {
        if let Modal::Settings(modal) = &mut self.modal {
            modal.focus = SettingsFocus::Categories;
        }
    }

    pub fn settings_enter(&mut self) {
        let (category, focus) = match &self.modal {
            Modal::Settings(modal) => (modal.category, modal.focus),
            _ => return,
        };
        match focus {
            SettingsFocus::Categories => {
                if settings_option_count(category) > 0 {
                    self.settings_focus_options();
                }
            }
            SettingsFocus::Options => self.settings_adjust(1),
        }
    }

    pub fn settings_select_category(&mut self, category: usize) {
        let category = category.min(SETTINGS_CATEGORIES - 1);
        if let Modal::Settings(modal) = &mut self.modal {
            modal.category = category;
            modal.option = 0;
            modal.focus = if settings_option_count(category) > 0 {
                SettingsFocus::Options
            } else {
                SettingsFocus::Categories
            };
        }
    }

    pub fn settings_select_option(&mut self, option: usize) {
        let Modal::Settings(modal) = &mut self.modal else { return };
        let count = settings_option_count(modal.category);
        if count == 0 {
            return;
        }
        modal.focus = SettingsFocus::Options;
        modal.option = option.min(count - 1);
        self.settings_adjust(1);
    }

    /// 不用钻进设置里，主界面按 s 就能把排序轮一圈喵~
    pub fn cycle_sort(&mut self) {
        self.settings.sort = self.settings.sort.next();
        self.save_config();
        self.reload_all();
        self.set_ok(format!("排序改成 {} 啦喵~", self.settings.sort.label()));
    }

    pub fn settings_adjust(&mut self, delta: isize) {
        let (category, option) = match &self.modal {
            Modal::Settings(modal) => (modal.category, modal.option),
            _ => return,
        };
        let reload = match (category, option) {
            (0, 0) => {
                let len = theme::THEMES.len() as isize;
                self.settings.theme = (self.settings.theme as isize + delta).rem_euclid(len) as usize;
                false
            }
            (0, 1) => {
                self.settings.show_meta = !self.settings.show_meta;
                false
            }
            (0, 2) => {
                self.settings.graphics = self.settings.graphics.toggle(delta.signum());
                false
            }
            (0, 3) => {
                self.settings.starship = !self.settings.starship;
                if !self.settings.starship {
                    self.starship.clear();
                }
                false
            }
            (0, 4) => {
                self.settings.git_status = !self.settings.git_status;
                self.reload_all();
                false
            }
            (1, 0) => {
                self.settings.show_hidden = !self.settings.show_hidden;
                true
            }
            (1, 1) => {
                self.settings.sort = if delta >= 0 { self.settings.sort.next() } else { self.settings.sort.prev() };
                true
            }
            (1, 2) => {
                self.settings.dirs_first = !self.settings.dirs_first;
                true
            }
            (2, 0) => {
                self.settings.confirm_delete = !self.settings.confirm_delete;
                false
            }
            _ => false,
        };
        if reload {
            self.reload_all();
        }
    }

    pub fn input_submit(&mut self) {
        let modal = std::mem::replace(&mut self.modal, Modal::None);
        let Modal::Input(input) = modal else { return };
        match &input.kind {
            InputKind::Create { dir } => {
                let names: Vec<String> = input
                    .value()
                    .split(',')
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_string)
                    .collect();
                if names.is_empty() {
                    self.set_err("先写一个名字吧喵~");
                    self.modal = Modal::Input(input);
                    return;
                }
                if let Some(bad) = names.iter().find(|name| !valid_name(name)) {
                    self.set_err(format!("这个名字不可以喵：{bad}"));
                    self.modal = Modal::Input(input);
                    return;
                }
                if names.len() != names.iter().collect::<std::collections::BTreeSet<_>>().len() {
                    self.set_err("同一个名字写了两次喵");
                    self.modal = Modal::Input(input);
                    return;
                }
                let base = self.panes[self.active].path.clone();
                if let Some(conflict) = names.iter().find(|name| crate::fsx::lexists(&base.join(name))) {
                    self.set_err(format!("已经有同名的小东西啦：{conflict}"));
                    self.modal = Modal::Input(input);
                    return;
                }
                let mut last = None;
                let mut failed = None;
                for name in &names {
                    let path = base.join(name);
                    let result = if *dir {
                        std::fs::create_dir(&path)
                    } else {
                        std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map(|_| ())
                    };
                    match result {
                        Ok(()) => last = Some(path),
                        Err(err) => {
                            failed = Some(format!("{name}: {err}"));
                            break;
                        }
                    }
                }
                self.refresh(self.active);
                if let Some(path) = last {
                    if let Some(pos) = self.panes[self.active].entries.iter().position(|entry| entry.path == path) {
                        self.panes[self.active].set_cursor(pos);
                    }
                }
                let kind = if *dir { "文件夹" } else { "文件" };
                if let Some(err) = failed {
                    self.set_err(format!("建到一半不顺利喵：{err}"));
                } else if names.len() == 1 {
                    self.set_ok(format!("新{kind} {} 做好啦喵~", names[0]));
                } else {
                    self.set_ok(format!("一次建好了 {} 个{kind}喵~", names.len()));
                }
            }
            InputKind::BookmarkCategory { index } => {
                let index = *index;
                let category = input.value();
                self.bookmark_set_category(index, &category);
            }
            InputKind::Rename(src) => {
                let value = input.value().trim().to_string();
                if !valid_name(&value) {
                    self.set_err("这个名字不可以喵，换一个吧");
                    self.modal = Modal::Input(input);
                    return;
                }
                let src = src.clone();
                let Some(parent) = src.parent() else { return };
                let target = parent.join(&value);
                if target == src {
                    self.set_ok("名字没有变喵~");
                    return;
                }
                if crate::fsx::lexists(&target) {
                    self.set_err("新名字被别的东西占啦喵");
                    self.modal = Modal::Input(input);
                    return;
                }
                match std::fs::rename(&src, &target) {
                    Ok(()) => {
                        self.refresh(self.active);
                        if let Some(pos) = self.panes[self.active].entries.iter().position(|e| e.path == target) {
                            self.panes[self.active].set_cursor(pos);
                        }
                        self.set_ok(format!("改好名字啦喵~ 现在叫 {value}"));
                    }
                    Err(err) => {
                        self.set_err(format!("改名失败喵：{err}"));
                        self.modal = Modal::Input(input);
                    }
                }
            }
            InputKind::TransferRename { conflict, src } => {
                let value = input.value().trim().to_string();
                if !valid_name(&value) {
                    self.set_err("这个名字不可以喵，换一个吧~");
                    self.modal = Modal::Input(input);
                    return;
                }
                let old_name = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let target = conflict.dest.join(&value);
                // 改成跟原来一样的话，对面还是被占着呀喵~
                if value == old_name && crate::fsx::lexists(&target) {
                    self.set_err("这个名字还是被占着喵，换一个吧~");
                    self.modal = Modal::Input(input);
                    return;
                }
                if crate::fsx::lexists(&target) {
                    self.set_err(format!("目标里已经有「{value}」啦，换个名字喵~"));
                    self.modal = Modal::Input(input);
                    return;
                }
                let conflict = conflict.clone();
                self.apply_transfer_renamed(conflict.op, &conflict.sources, &conflict.dest, &value);
            }
        }
    }

    pub fn toggle_create_mode(&mut self) {
        if let Modal::Input(input) = &mut self.modal {
            if let InputKind::Create { dir } = &mut input.kind {
                *dir = !*dir;
            }
        }
    }

    pub fn set_create_mode(&mut self, dir: bool) {
        if let Modal::Input(input) = &mut self.modal {
            if matches!(input.kind, InputKind::Create { .. }) {
                input.kind = InputKind::Create { dir };
            }
        }
    }

    pub fn select_all(&mut self) {
        let pane = &mut self.panes[self.active];
        if pane.entries.is_empty() {
            self.set_ok("这个窗格是空的喵");
            return;
        }
        if pane.selected.len() == pane.entries.len() {
            pane.selected.clear();
            self.set_ok("全部取消选中啦喵~");
        } else {
            pane.selected = pane.entries.iter().map(|e| e.path.clone()).collect();
            let count = pane.selected.len();
            self.set_ok(format!("选中了 {count} 个喵~"));
        }
    }

    pub fn clear_selection(&mut self) {
        let pane = &mut self.panes[self.active];
        if pane.selected.is_empty() {
            return;
        }
        pane.selected.clear();
        self.set_ok("选择清空啦喵~");
    }
}

fn valid_name(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && !value.contains('/')
        && !value.contains('\0')
        && !value.chars().any(char::is_control)
}
