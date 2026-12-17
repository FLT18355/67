// 菜单、编辑器、搬运和删除的核心爪子喵~
use crate::archive;
use crate::fsx;
use crate::media;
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
        let single_image = single && targets.first().is_some_and(|path| !path.is_dir() && fsx::is_image(path));
        let has_archive = targets.iter().any(|path| archive::is_archive(path));
        let in_archive = pane.archive.is_some();
        let has = count > 0;
        // 有小音符可以搬来搬去的时候才点亮这一项喵~
        let has_audio = targets.iter().any(|path| !path.is_dir() && media::is_audio(path))
            && media::ffmpeg_available();
        let entries = vec![
            MenuEntry { action: MenuAction::Open, enabled: single_is_file },
            MenuEntry { action: MenuAction::View, enabled: single_image },
            MenuEntry { action: MenuAction::New, enabled: true },
            MenuEntry { action: MenuAction::SystemOpen, enabled: single },
            MenuEntry { action: MenuAction::ExtractHere, enabled: has_archive },
            MenuEntry { action: MenuAction::Detail, enabled: has },
            MenuEntry { action: MenuAction::Chmod, enabled: has && !in_archive },
            MenuEntry { action: MenuAction::ExtractOther, enabled: has_archive },
            MenuEntry { action: MenuAction::Rename, enabled: single },
            MenuEntry { action: MenuAction::BatchRename, enabled: count >= 1 },
            MenuEntry { action: MenuAction::Compress, enabled: has },
            MenuEntry { action: MenuAction::Convert, enabled: has_audio && !in_archive },
            MenuEntry { action: MenuAction::Copy, enabled: has },
            MenuEntry { action: MenuAction::Bookmarks, enabled: true },
            MenuEntry { action: MenuAction::BookmarkAdd, enabled: true },
            MenuEntry { action: MenuAction::Move, enabled: has },
            MenuEntry { action: MenuAction::Delete, enabled: has },
            MenuEntry { action: MenuAction::Settings, enabled: true },
            MenuEntry { action: MenuAction::SelectAll, enabled: has },
            // 一共二十个小按钮，刚好一屏不用滚喵~ 复制路径走 y 键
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
            MenuAction::View => self.view_image(),
            MenuAction::SystemOpen => self.system_open(),
            MenuAction::Detail => self.open_info(),
            MenuAction::Copy => self.start_transfer(TransferOp::Copy),
            MenuAction::Move => self.start_transfer(TransferOp::Move),
            MenuAction::Rename => self.rename_input(),
            MenuAction::BatchRename => self.open_batch(),
            MenuAction::Delete => self.delete_request(),
            MenuAction::New => self.open_create(true),
            MenuAction::ExtractHere => self.extract_selected(false),
            MenuAction::ExtractOther => self.extract_selected(true),
            MenuAction::Compress => self.open_compress(),
            MenuAction::Convert => self.open_convert(),
            MenuAction::Bookmarks => self.open_bookmarks(),
            MenuAction::BookmarkAdd => self.bookmark_add(),
            MenuAction::Chmod => self.open_chmod(),
            MenuAction::SelectAll => self.select_all(),
            MenuAction::Settings => self.open_settings(),
            MenuAction::Quit => self.quit = true,
        }
    }

    /// 把路径递给剪贴板喵~ 有专门的小工具就用它，没有就让终端自己收下（OSC 52）
    pub fn copy_path(&mut self) {
        let targets = self.targets();
        if targets.is_empty() {
            self.set_err("没选中东西，没路径可以复制喵");
            return;
        }
        let text = targets
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let count = targets.len();
        if let Some(tool) = put_clipboard(&text) {
            self.set_ok(format!("{count} 条路径已经放好喵~（{tool}）"));
        } else {
            self.set_ok(format!("{count} 条路径交给终端剪贴板啦喵~（OSC 52）"));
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
        } else if archive::is_archive(&path) {
            self.enter_archive(path);
        } else if fsx::is_image(&path) {
            self.view_image();
        } else {
            self.editor = Some(path);
            self.set_ok("正在叫出编辑器喵~");
        }
    }

    pub fn view_image(&mut self) {
        let Some(path) = self.single_target() else {
            self.set_err("一次看一张图片就好啦喵");
            return;
        };
        if !fsx::is_image(&path) {
            self.set_err("这个不是图片喵");
            return;
        }
        self.viewer = Some(path);
        self.set_ok("打开全屏看图啦喵~");
    }

    pub fn enter_archive(&mut self, path: PathBuf) {
        if self.panes[self.active].archive.is_some() {
            self.set_err("压缩包里面就先不套娃啦喵~");
            return;
        }
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match archive::open_temp(&path) {
            Ok(root) => {
                let pane = &mut self.panes[self.active];
                pane.path = root.clone();
                pane.archive = Some(ArchiveView { origin: path, root });
                pane.selected.clear();
                pane.cursor = 0;
                pane.offset = 0;
                self.refresh(self.active);
                self.set_ok(format!("进入压缩包 {} 啦喵~", fsx::clean(&name)));
            }
            Err(err) => self.set_err(format!("打不开这个压缩包喵：{err}")),
        }
    }

    pub fn leave_archive(&mut self) -> bool {
        let index = self.active;
        let Some(view) = self.panes[index].archive.take() else { return false };
        let origin = view.origin.clone();
        let _ = std::fs::remove_dir_all(&view.root);
        let pane = &mut self.panes[index];
        pane.path = origin.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("/"));
        pane.selected.clear();
        pane.offset = 0;
        self.refresh(index);
        if let Some(pos) = self.panes[index].entries.iter().position(|entry| entry.path == origin) {
            self.panes[index].set_cursor(pos);
        }
        self.set_ok("离开压缩包啦喵~");
        true
    }

    fn detach_archive(&mut self, index: usize, target: &Path) {
        let Some(view) = &self.panes[index].archive else { return };
        if target.starts_with(&view.root) {
            return;
        }
        let view = self.panes[index].archive.take().unwrap();
        let _ = std::fs::remove_dir_all(&view.root);
    }

    pub fn jump_to(&mut self, path: PathBuf) {
        let index = self.active;
        if path.is_dir() {
            self.enter_dir(index, path);
            return;
        }
        let Some(parent) = path.parent().map(Path::to_path_buf) else { return };
        self.detach_archive(index, &parent);
        let pane = &mut self.panes[index];
        pane.path = parent;
        pane.selected.clear();
        pane.offset = 0;
        self.refresh(index);
        if let Some(pos) = self.panes[index].entries.iter().position(|entry| entry.path == path) {
            self.panes[index].set_cursor(pos);
        }
    }

    pub fn open_search(&mut self) {
        let base = self.panes[self.active].path.clone();
        let label = self.panes[self.active].display_path();
        self.modal = Modal::Search(SearchModal {
            base,
            label,
            chars: Vec::new(),
            cursor: 0,
            results: Vec::new(),
            selected: 0,
            offset: 0,
            truncated: false,
            recursive: false,
            pending: false,
            error: None,
        });
    }

    pub fn search_refresh(&mut self) {
        let (query, recursive) = match &self.modal {
            Modal::Search(search) => (search.chars.iter().collect::<String>(), search.recursive),
            _ => return,
        };
        if query.trim().is_empty() {
            if let Modal::Search(search) = &mut self.modal {
                search.results.clear();
                search.truncated = false;
                search.selected = 0;
                search.offset = 0;
                search.pending = false;
                search.error = None;
            }
            return;
        }
        if !recursive {
            let needle = query.trim().to_lowercase();
            let results: Vec<PathBuf> = self.panes[self.active]
                .entries
                .iter()
                .filter(|entry| entry.name.to_lowercase().contains(&needle))
                .map(|entry| entry.path.clone())
                .collect();
            if let Modal::Search(search) = &mut self.modal {
                search.selected = 0;
                search.offset = 0;
                search.error = None;
                search.results = results;
                search.truncated = false;
                search.pending = false;
            }
            return;
        }
        // 递归搜索丢给后台小助手，敲字的时候界面一点都不卡喵~
        self.queue_search();
    }

    pub fn toggle_search_scope(&mut self) {
        if let Modal::Search(search) = &mut self.modal {
            search.recursive = !search.recursive;
        }
        self.search_refresh();
    }

    pub fn set_search_scope(&mut self, recursive: bool) {
        if let Modal::Search(search) = &mut self.modal {
            if search.recursive != recursive {
                search.recursive = recursive;
            }
        }
        self.search_refresh();
    }

    pub fn search_move(&mut self, delta: isize) {
        if let Modal::Search(search) = &mut self.modal {
            if search.results.is_empty() {
                return;
            }
            let last = search.results.len() - 1;
            search.selected = (search.selected as isize + delta).clamp(0, last as isize) as usize;
        }
    }

    pub fn search_apply(&mut self) {
        let modal = std::mem::replace(&mut self.modal, Modal::None);
        let Modal::Search(search) = modal else { return };
        let Some(path) = search.results.get(search.selected).cloned() else {
            self.set_err("还没有找到东西喵");
            return;
        };
        self.jump_to(path);
    }

    pub fn search_select(&mut self, index: usize) {
        if let Modal::Search(search) = &mut self.modal {
            if index < search.results.len() {
                search.selected = index;
            }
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
        self.detach_archive(index, &path);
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
        if let Some(view) = &self.panes[index].archive {
            if self.panes[index].path == view.root {
                self.leave_archive();
                return;
            }
        }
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
        let pane = &self.panes[self.active];
        if pane.selected.len() > 1 {
            let paths = pane.selected_paths();
            // 递归统计丢给后台，先让窗口弹出来喵~
            let (tx, rx) = std::sync::mpsc::channel();
            let task = paths.clone();
            std::thread::spawn(move || {
                let _ = tx.send(fsx::summarize(&task));
            });
            self.pending_summary = Some(rx);
            self.modal = Modal::MultiInfo(MultiInfoModal {
                paths,
                scroll: 0,
                summary: fsx::Summary { files: 0, dirs: 0, links: 0, bytes: 0, missing: 0 },
                pending: true,
            });
            return;
        }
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

    pub fn open_bookmarks(&mut self) {
        self.modal = Modal::Bookmarks(BookmarksModal { chars: Vec::new(), cursor: 0, selected: 0 });
    }

    pub fn bookmark_matches(&self) -> Vec<usize> {
        let query = match &self.modal {
            Modal::Bookmarks(bookmarks) => bookmarks.chars.iter().collect::<String>(),
            _ => String::new(),
        };
        bookmark_filter(&self.settings.bookmarks, &query)
    }

    pub fn bookmark_add(&mut self) {
        let pane = &self.panes[self.active];
        if pane.archive.is_some() {
            self.set_err("压缩包里先不收藏啦喵");
            return;
        }
        let mut targets = pane.selected_paths();
        if targets.is_empty() {
            targets.push(pane.path.clone());
        }
        let category = self.bookmark_category.clone();
        let mut added = 0;
        for path in targets {
            if self.settings.bookmarks.iter().any(|item| item.path == path) {
                continue;
            }
            self.settings.bookmarks.push(Bookmark { path, category: category.clone() });
            added += 1;
        }
        if added == 0 {
            self.set_ok("已经收藏过啦喵~");
            return;
        }
        self.save_config();
        self.set_ok(format!("收藏了 {added} 个书签喵~ 分类：{category}"));
    }

    pub fn bookmark_move(&mut self, delta: isize) {
        let len = self.bookmark_matches().len();
        if let Modal::Bookmarks(bookmarks) = &mut self.modal {
            if len == 0 {
                return;
            }
            bookmarks.selected = (bookmarks.selected as isize + delta).clamp(0, len as isize - 1) as usize;
        }
    }

    pub fn bookmark_apply(&mut self) {
        let modal = std::mem::replace(&mut self.modal, Modal::None);
        let Modal::Bookmarks(bookmarks) = modal else { return };
        let query = bookmarks.chars.iter().collect::<String>();
        let matches = bookmark_filter(&self.settings.bookmarks, &query);
        let Some(index) = matches.get(bookmarks.selected).copied() else {
            self.set_err("还没有这个书签喵");
            return;
        };
        let path = self.settings.bookmarks[index].path.clone();
        if !crate::fsx::lexists(&path) {
            self.set_err(format!("书签指向的东西不见啦：{}", path.display()));
            return;
        }
        self.jump_to(path);
        self.set_ok("顺着书签跳过来啦喵~");
    }

    pub fn bookmark_delete(&mut self) {
        let matches = match &self.modal {
            Modal::Bookmarks(bookmarks) => {
                let query = bookmarks.chars.iter().collect::<String>();
                bookmark_filter(&self.settings.bookmarks, &query)
            }
            _ => return,
        };
        let selected = match &self.modal {
            Modal::Bookmarks(bookmarks) => bookmarks.selected,
            _ => return,
        };
        let Some(index) = matches.get(selected).copied() else { return };
        if index < self.settings.bookmarks.len() {
            let bookmark = self.settings.bookmarks.remove(index);
            self.save_config();
            if let Modal::Bookmarks(bookmarks) = &mut self.modal {
                bookmarks.selected = bookmarks.selected.min(self.settings.bookmarks.len().saturating_sub(1));
            }
            self.set_ok(format!("把书签移走啦喵~ {}", crate::ui::pretty_path(&bookmark.path)));
        }
    }

    pub fn bookmark_edit_category(&mut self) {
        let index = {
            let matches = self.bookmark_matches();
            let Modal::Bookmarks(bookmarks) = &self.modal else { return };
            matches.get(bookmarks.selected).copied()
        };
        let Some(index) = index else { return };
        let Some(bookmark) = self.settings.bookmarks.get(index) else { return };
        let category = bookmark.category.clone();
        self.modal = Modal::Input(Input::new(InputKind::BookmarkCategory { index }, &category));
    }

    pub fn bookmark_set_category(&mut self, index: usize, category: &str) {
        let category = if category.trim().is_empty() {
            DEFAULT_BOOKMARK_CATEGORY.to_string()
        } else {
            category.trim().to_string()
        };
        let Some(bookmark) = self.settings.bookmarks.get_mut(index) else { return };
        bookmark.category = category.clone();
        self.bookmark_category = category.clone();
        self.save_config();
        let selected = bookmark_filter(&self.settings.bookmarks, "")
            .iter()
            .position(|item| *item == index)
            .unwrap_or(0);
        self.modal = Modal::Bookmarks(BookmarksModal { chars: Vec::new(), cursor: 0, selected });
        self.set_ok(format!("分类改成「{category}」啦喵~"));
    }

    pub fn bookmark_select_index(&mut self, index: usize) {
        let matches = self.bookmark_matches();
        if let Some(position) = matches.iter().position(|item| *item == index) {
            if let Modal::Bookmarks(bookmarks) = &mut self.modal {
                bookmarks.selected = position;
            }
        }
    }

    pub fn open_chmod(&mut self) {
        if self.panes[self.active].archive.is_some() {
            self.set_err("压缩包里先不改权限啦喵");
            return;
        }
        let paths = self.targets();
        if paths.is_empty() {
            self.set_err("没有选中任何东西喵");
            return;
        }
        let mut mode = if paths[0].is_dir() { 0o755 } else { 0o644 };
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(meta) = std::fs::metadata(&paths[0]) {
                mode = meta.permissions().mode() & 0o777;
            }
        }
        self.modal = Modal::Chmod(ChmodModal { paths, mode, cursor: 0, recursive: false });
        self.set_ok("空格切换权限位，Enter 应用喵~");
    }

    pub fn chmod_toggle(&mut self) {
        if let Modal::Chmod(chmod) = &mut self.modal {
            chmod.mode ^= 1 << (8 - chmod.cursor.min(8));
        }
    }

    pub fn chmod_toggle_recursive(&mut self) {
        if let Modal::Chmod(chmod) = &mut self.modal {
            chmod.recursive = !chmod.recursive;
        }
    }

    pub fn chmod_apply(&mut self) {
        let modal = std::mem::replace(&mut self.modal, Modal::None);
        let Modal::Chmod(chmod) = modal else { return };
        let mode = chmod.mode & 0o777;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut done = 0usize;
            let mut failed = 0usize;
            let mut last_error = None;
            for path in &chmod.paths {
                let mut stack = vec![path.clone()];
                if chmod.recursive && path.is_dir() {
                    while let Some(item) = stack.pop() {
                        match std::fs::set_permissions(&item, std::fs::Permissions::from_mode(mode)) {
                            Ok(()) => done += 1,
                            Err(err) => {
                                failed += 1;
                                last_error = Some(format!("{}: {err}", item.display()));
                            }
                        }
                        if let Ok(entries) = std::fs::read_dir(&item) {
                            for entry in entries.flatten() {
                                if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                                    stack.push(entry.path());
                                }
                            }
                        }
                    }
                } else {
                    match std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)) {
                        Ok(()) => done += 1,
                        Err(err) => {
                            failed += 1;
                            last_error = Some(format!("{}: {err}", path.display()));
                        }
                    }
                }
            }
            self.reload_all();
            if failed == 0 {
                self.set_ok(format!("权限改成 {:03o} 啦喵~ 共 {done} 项", mode));
            } else {
                let detail = last_error.unwrap_or_default();
                self.set_err(format!("有 {failed} 项没改成喵：{detail}"));
            }
        }
        #[cfg(not(unix))]
        {
            let _ = chmod.paths;
            self.set_err("这个平台暂时改不了权限喵");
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

    /// 批量重命名喵~ 文件归文件、文件夹归文件夹，混在一起就不干
    pub fn open_batch(&mut self) {
        let paths = self.targets();
        if paths.is_empty() {
            self.set_err("没有选中任何东西喵");
            return;
        }
        // 文件和文件夹不能混着改，不然 {ext} 该给谁用都说不清啦喵~
        let dirs = paths.iter().filter(|path| fsx::is_real_dir(path)).count();
        if dirs != 0 && dirs != paths.len() {
            self.set_err("文件和文件夹不能混着批量改名喵，分开来弄吧");
            return;
        }
        let is_dir = dirs == paths.len();
        let pattern = if paths.len() == 1 { "{name}" } else { "{n}" };
        let chars: Vec<char> = pattern.chars().collect();
        let cursor = chars.len();
        self.modal = Modal::Batch(BatchModal {
            paths,
            is_dir,
            chars,
            cursor,
            preview: Vec::new(),
            error: None,
        });
        self.batch_refresh();
    }

    /// 模式一改就重算预览，顺手把撞名的问题提前说出来喵~
    pub fn batch_refresh(&mut self) {
        let Modal::Batch(dialog) = &mut self.modal else { return };
        let pattern: String = dialog.chars.iter().collect();
        match crate::batch::plan(&dialog.paths, &pattern) {
            Ok(preview) => {
                dialog.preview = preview;
                dialog.error = None;
            }
            Err(err) => {
                dialog.preview.clear();
                dialog.error = Some(err);
            }
        }
    }

    pub fn batch_apply(&mut self) {
        let Modal::Batch(dialog) = &self.modal else { return };
        let Some(error) = dialog.error.clone() else {
            let preview = dialog.preview.clone();
            let paths = dialog.paths.clone();
            self.modal = Modal::None;
            self.batch_rename(&paths, &preview);
            return;
        };
        self.set_err(error);
    }

    fn batch_rename(&mut self, paths: &[PathBuf], preview: &[(String, String)]) {
        let mut ok = 0usize;
        let mut failed: Vec<String> = Vec::new();
        for (path, (old, new)) in paths.iter().zip(preview) {
            if old == new {
                continue;
            }
            let Some(parent) = path.parent() else { continue };
            let target = parent.join(new);
            if fsx::lexists(&target) {
                failed.push(format!("{old}：{new} 已经存在"));
                continue;
            }
            match std::fs::rename(path, &target) {
                Ok(()) => ok += 1,
                Err(err) => failed.push(format!("{old}：{err}")),
            }
        }
        self.reload_all();
        if failed.is_empty() {
            self.set_ok(format!("{ok} 个名字换好啦喵~"));
        } else {
            self.set_err(format!("{ok} 个改好了，{} 个没成：{}", failed.len(), failed.join("；")));
        }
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
            if op == TransferOp::Copy {
                // 同一个目录里复制，就乖乖生成带 (1) 的副本，不打扰原文件喵~
                self.apply_transfer(TransferOp::Copy, &sources, &dest, 2, None);
                return;
            }
            self.set_err("两个窗格在同一个目录，想搬家先让一边换个地方吧喵~");
            return;
        }
        let dest_canon = dest.canonicalize().ok();
        for src in &sources {
            if src.is_dir() {
                let inside = dest.starts_with(src)
                    || dest_canon
                        .as_ref()
                        .is_some_and(|d| src.canonicalize().ok().is_some_and(|s| d.starts_with(s)));
                if inside {
                    self.set_err("不能把文件夹搬进它自己里面喵");
                    return;
                }
            }
        }
        let conflicts = sources
            .iter()
            .filter(|src| src.file_name().is_some_and(|name| fsx::lexists(&dest.join(name))))
            .count();
        if conflicts > 0 {
            self.modal = Modal::Conflict(Conflict { op, sources, dest, cursor: 0 });
        } else {
            self.apply_transfer(op, &sources, &dest, 0, None);
        }
    }

    pub fn conflict_apply(&mut self, choice: usize) {
        let modal = std::mem::replace(&mut self.modal, Modal::None);
        let Modal::Conflict(conflict) = modal else { return };
        match choice {
            0 | 1 | 2 => self.apply_transfer(conflict.op, &conflict.sources, &conflict.dest, choice, None),
            3 => {
                // 先挑第一个撞名的，改好它的新名字再接着搬喵~
                let first = conflict
                    .sources
                    .iter()
                    .find(|src| src.file_name().is_some_and(|name| fsx::lexists(&conflict.dest.join(name))))
                    .cloned();
                let Some(src) = first else {
                    self.apply_transfer(conflict.op, &conflict.sources, &conflict.dest, 2, None);
                    return;
                };
                let name = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                self.modal = Modal::Input(Input::new(InputKind::TransferRename { conflict, src }, &name));
            }
            _ => self.set_ok("好哒，这次先不动喵~"),
        }
    }

    // 用户亲手改了第一个冲突项的名字，剩下撞名的就自动加编号喵~
    pub(crate) fn apply_transfer_renamed(&mut self, op: TransferOp, sources: &[PathBuf], dest: &Path, new_name: &str) {
        self.apply_transfer(op, sources, dest, 3, Some(new_name.to_string()));
    }

    fn apply_transfer(&mut self, op: TransferOp, sources: &[PathBuf], dest: &Path, choice: usize, first_rename: Option<String>) {
        let mut done = 0;
        let mut skipped = 0;
        let mut failed = 0;
        let mut renamed = 0;
        let mut last = String::new();
        let mut pending_name = first_rename;
        for src in sources {
            let Some(name) = src.file_name() else { continue };
            let mut target = dest.join(name);
            if fsx::lexists(&target) {
                if let Some(new_name) = pending_name.take() {
                    // 第一个撞名项用主人起的新名字，要是又被占了就再补个编号喵~
                    target = dest.join(&new_name);
                    if fsx::lexists(&target) {
                        target = fsx::unique_path(&target);
                    }
                    renamed += 1;
                } else {
                    match choice {
                        0 => {
                            skipped += 1;
                            continue;
                        }
                        1 => {
                            // 覆盖时如果一边是文件夹一边不是，就温柔地留两份啦~
                            if fsx::type_mismatch(src, &target) {
                                target = fsx::unique_path(&target);
                                renamed += 1;
                            }
                        }
                        // 2 和 3（剩下没亲手改名的）都自动加 (1) 留两边喵~
                        _ => {
                            target = fsx::unique_path(&target);
                            renamed += 1;
                        }
                    }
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
        if renamed > 0 {
            msg.push_str(&format!("，{renamed} 个换了新名字"));
        }
        if skipped > 0 {
            msg.push_str(&format!("，跳过 {skipped} 个同名的"));
        }
        if failed == 0 {
            self.set_ok(msg);
        } else {
            self.set_err(format!("{msg}，{failed} 个失败：{last}"));
        }
    }

    // 打开音频转换小窗口喵~
    pub fn open_convert(&mut self) {
        if !media::ffmpeg_available() {
            self.set_err("系统里还没装 ffmpeg 喵，装好再来转吧~");
            return;
        }
        let sources = self.targets();
        let audios: Vec<PathBuf> = sources
            .iter()
            .filter(|path| !path.is_dir() && media::is_audio(path))
            .cloned()
            .collect();
        if audios.is_empty() {
            self.set_err("选中的东西里没有音乐文件喵");
            return;
        }
        self.modal = Modal::Convert(ConvertModal {
            sources: audios,
            base: self.panes[self.active].path.clone(),
            format: 0,
            error: None,
        });
    }

    pub fn convert_cycle(&mut self, delta: isize) {
        if let Modal::Convert(dialog) = &mut self.modal {
            let total = media::AudioFormat::ALL.len() as isize;
            let next = (dialog.format as isize + delta).rem_euclid(total) as usize;
            dialog.format = next;
            dialog.error = None;
        }
    }

    pub fn apply_convert(&mut self) {
        let modal = std::mem::replace(&mut self.modal, Modal::None);
        let Modal::Convert(dialog) = modal else { return };
        let Some(format) = media::AudioFormat::ALL.get(dialog.format).copied() else {
            self.set_err("这个格式不认识喵");
            return;
        };
        let rx = media::spawn_convert(dialog.sources, dialog.base, format);
        self.pending_convert = Some(rx);
        self.converting = true;
        self.set_ok(format!("正在转成 {} 喵… 转好了会告诉主人~", format.label()));
    }

    // 后台数完了就填进多选详情喵~
    pub fn poll_summary(&mut self) -> bool {
        let Some(rx) = &self.pending_summary else { return false };
        match rx.try_recv() {
            Ok(summary) => {
                self.pending_summary = None;
                if let Modal::MultiInfo(modal) = &mut self.modal {
                    modal.summary = summary;
                    modal.pending = false;
                }
                true
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => false,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.pending_summary = None;
                if let Modal::MultiInfo(modal) = &mut self.modal {
                    modal.pending = false;
                }
                true
            }
        }
    }
    // 转换在后台跑，转完了自己来汇报喵
    pub fn poll_convert(&mut self) -> bool {
        let Some(rx) = &self.pending_convert else { return false };
        match rx.try_recv() {
            Ok(report) => {
                self.pending_convert = None;
                self.converting = false;
                if report.failed.is_empty() {
                    self.set_ok(format!(
                        "喵~ 转好了 {} 个 {}，就在 {}",
                        report.ok,
                        report.format.label(),
                        fsx::clean(&report.out.to_string_lossy())
                    ));
                } else {
                    self.set_err(format!(
                        "{} 个转好了，{} 个失败：{}",
                        report.ok,
                        report.failed.len(),
                        report.failed.join("；")
                    ));
                }
                self.reload_all();
                true
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => false,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.pending_convert = None;
                self.converting = false;
                self.set_err("转换小助手跑丢了喵");
                true
            }
        }
    }
}

/// 把文字塞进剪贴板喵~ 按优先级试试身边的小工具，全都找不到就走 OSC 52
fn put_clipboard(text: &str) -> Option<&'static str> {
    use std::io::Write as _;
    const CANDIDATES: [(&str, &[&str]); 4] = [
        ("termux-clipboard-set", &[]),
        ("wl-copy", &[]),
        ("xclip", &["-selection", "clipboard"]),
        ("xsel", &["-b", "-i"]),
    ];
    for (tool, args) in CANDIDATES {
        if !archive::tool_exists(tool) {
            continue;
        }
        let spawned = Command::new(tool)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(mut child) = spawned {
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = stdin.write_all(text.as_bytes());
            }
            child.stdin.take();
            if child.wait().is_ok_and(|status| status.success()) {
                return Some(tool);
            }
        }
    }
    // 没有小工具也没关系，OSC 52 让终端自己往剪贴板里放喵~
    let encoded = base64(text.as_bytes());
    let mut out = std::io::stdout();
    let written = write!(out, "\x1b]52;c;{encoded}\x07").and_then(|_| out.flush());
    written.ok().map(|_| "OSC 52")
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[(triple >> 18) as usize & 63] as char);
        out.push(TABLE[(triple >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { TABLE[(triple >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[triple as usize & 63] as char } else { '=' });
    }
    out
}
