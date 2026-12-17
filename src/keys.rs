// 键盘的小耳朵喵~ 四向菜单和平铺设置都从这里听懂
use crate::state::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl App {
    pub fn on_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        let mode = match &self.modal {
            Modal::None => 0,
            Modal::Menu(_) => 1,
            Modal::Settings(_) => 2,
            Modal::Confirm(_) => 3,
            Modal::Conflict(_) => 4,
            Modal::Input(_) => 5,
            Modal::Help(_) => 6,
            Modal::Info(_) => 7,
            Modal::Compress(_) => 8,
            Modal::Search(_) => 9,
            Modal::MultiInfo(_) => 10,
            Modal::Bookmarks(_) => 11,
            Modal::Chmod(_) => 12,
            Modal::Convert(_) => 13,
            Modal::Batch(_) => 14,
        };
        match mode {
            0 => self.key_main(key),
            1 => self.key_menu(key),
            2 => self.key_settings(key),
            3 => self.key_confirm(key),
            4 => self.key_conflict(key),
            5 => self.key_input(key),
            6 => self.key_help(key),
            7 => self.key_info(key),
            8 => self.key_compress(key),
            9 => self.key_search(key),
            10 => self.key_multi_info(key),
            11 => self.key_bookmarks(key),
            12 => self.key_chmod(key),
            13 => self.key_convert(key),
            _ => self.key_batch(key),
        }
    }

    fn key_main(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Char('q') if !ctrl => self.quit = true,
            KeyCode::Char('/') if !ctrl => self.open_search(),
            KeyCode::Char('b') if !ctrl => self.open_bookmarks(),
            KeyCode::Char('B') => self.bookmark_add(),
            KeyCode::Char('v') if !ctrl => self.view_image(),
            KeyCode::Char('p') if !ctrl => self.open_chmod(),
            KeyCode::Tab => self.active = self.other(),
            KeyCode::Left | KeyCode::Right => self.active = self.other(),
            KeyCode::Up | KeyCode::Char('k') if !ctrl => self.panes[self.active].cursor_by(-1),
            KeyCode::Down | KeyCode::Char('j') if !ctrl => self.panes[self.active].cursor_by(1),
            KeyCode::PageUp => self.panes[self.active].cursor_by(-10),
            KeyCode::PageDown => self.panes[self.active].cursor_by(10),
            KeyCode::Home | KeyCode::Char('g') if !ctrl => self.panes[self.active].set_cursor(0),
            KeyCode::End | KeyCode::Char('G') => {
                let last = self.panes[self.active].entries.len().saturating_sub(1);
                self.panes[self.active].set_cursor(last);
            }
            KeyCode::Enter | KeyCode::Char('l') if !ctrl => self.open_current(),
            KeyCode::Backspace | KeyCode::Char('h') if !ctrl => self.go_parent(),
            KeyCode::Char(' ') => self.panes[self.active].toggle(),
            KeyCode::Char('a') if !ctrl => self.select_all(),
            KeyCode::Char('s') if !ctrl => self.cycle_sort(),
            KeyCode::Char('y') if !ctrl => self.copy_path(),
            KeyCode::Char('m') if !ctrl => self.open_menu(),
            KeyCode::Char('n') if !ctrl => self.open_create(true),
            KeyCode::Char('t') if !ctrl => self.open_create(false),
            KeyCode::Char('i') if !ctrl => self.open_info(),
            KeyCode::Char('r') if !ctrl => self.rename_input(),
            // 大写 R 是一整排一起改名喵~
            KeyCode::Char('R') => self.open_batch(),
            KeyCode::Char('d') if !ctrl => self.delete_request(),
            KeyCode::Char('x') if !ctrl => self.system_open(),
            KeyCode::Char('e') if !ctrl => self.extract_selected(false),
            KeyCode::Char('E') => self.extract_selected(true),
            KeyCode::Char('z') if !ctrl => self.open_compress(),
            // A 是按小音符的键喵~
            KeyCode::Char('A') => self.open_convert(),
            KeyCode::F(2) | KeyCode::Char(',') => self.open_settings(),
            KeyCode::F(1) | KeyCode::Char('?') => self.modal = Modal::Help(HelpModal::default()),
            KeyCode::F(5) => {
                self.reload_all();
                self.set_ok("刷新好啦喵~");
            }
            KeyCode::Char('r') if ctrl => {
                self.reload_all();
                self.set_ok("刷新好啦喵~");
            }
            KeyCode::Esc => self.clear_selection(),
            _ => {}
        }
    }

    fn key_menu(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => self.modal = Modal::None,
            KeyCode::Up | KeyCode::Char('k') => self.menu_vertical(-1),
            KeyCode::Down | KeyCode::Char('j') => self.menu_vertical(1),
            KeyCode::Left => self.menu_horizontal(-1),
            KeyCode::Right => self.menu_horizontal(1),
            KeyCode::Enter => self.activate_menu(),
            KeyCode::F(5) => {
                self.modal = Modal::None;
                self.reload_all();
            }
            KeyCode::F(2) => self.open_settings(),
            KeyCode::Char(ch) if !ctrl => {
                self.menu_hotkey(&ch.to_string());
            }
            _ => {}
        }
    }

    fn key_settings(&mut self, key: KeyEvent) {
        let (focus, category, option) = match &self.modal {
            Modal::Settings(modal) => (modal.focus, modal.category, modal.option),
            _ => return,
        };
        let _ = (category, option);
        match key.code {
            KeyCode::Esc | KeyCode::F(2) | KeyCode::Char('q') => self.close_settings(),
            KeyCode::Up | KeyCode::Char('k') => self.settings_move(-1),
            KeyCode::Down | KeyCode::Char('j') => self.settings_move(1),
            KeyCode::Left => {
                if focus == SettingsFocus::Options {
                    self.settings_adjust(-1);
                } else {
                    self.settings_move(-1);
                }
            }
            KeyCode::Right => {
                if focus == SettingsFocus::Categories {
                    self.settings_focus_options();
                } else {
                    self.settings_adjust(1);
                }
            }
            KeyCode::Tab => {
                if focus == SettingsFocus::Categories {
                    self.settings_focus_options();
                } else {
                    self.settings_focus_categories();
                }
            }
            KeyCode::Backspace => self.settings_focus_categories(),
            KeyCode::Enter | KeyCode::Char(' ') => self.settings_enter(),
            _ => {}
        }
    }

    fn key_confirm(&mut self, key: KeyEvent) {
        let yes = match &self.modal {
            Modal::Confirm(confirm) => confirm.yes,
            _ => return,
        };
        match key.code {
            KeyCode::Esc | KeyCode::Char('n') => self.delete_apply(false),
            KeyCode::Char('y') => self.delete_apply(true),
            KeyCode::Left | KeyCode::Right | KeyCode::Tab | KeyCode::Char('h') | KeyCode::Char('l') => {
                self.modal = Modal::Confirm(Confirm {
                    paths: match &self.modal {
                        Modal::Confirm(c) => c.paths.clone(),
                        _ => Vec::new(),
                    },
                    yes: !yes,
                });
            }
            KeyCode::Enter => self.delete_apply(yes),
            _ => {}
        }
    }

    fn key_conflict(&mut self, key: KeyEvent) {
        let cursor = match &self.modal {
            Modal::Conflict(c) => c.cursor,
            _ => return,
        };
        let total = CONFLICT_CHOICES.len();
        match key.code {
            KeyCode::Esc => self.conflict_apply(total - 1),
            KeyCode::Up => {
                if let Modal::Conflict(c) = &mut self.modal {
                    c.cursor = (c.cursor + total - 1) % total;
                }
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                if let Modal::Conflict(c) = &mut self.modal {
                    c.cursor = (c.cursor + 1) % total;
                }
            }
            KeyCode::Enter => self.conflict_apply(cursor),
            KeyCode::Char('s') | KeyCode::Char('1') => self.conflict_apply(0),
            KeyCode::Char('o') | KeyCode::Char('2') => self.conflict_apply(1),
            KeyCode::Char('k') | KeyCode::Char('3') => self.conflict_apply(2),
            // 先起个新名字再放过去喵~
            KeyCode::Char('n') | KeyCode::Char('4') => self.conflict_apply(3),
            KeyCode::Char('5') => self.conflict_apply(total - 1),
            _ => {}
        }
    }

    fn key_input(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let Modal::Input(input) = &mut self.modal else { return };
        match key.code {
            KeyCode::Esc => self.modal = Modal::None,
            KeyCode::Enter => self.input_submit(),
            KeyCode::Tab => self.toggle_create_mode(),
            KeyCode::Backspace => input.backspace(),
            KeyCode::Delete => input.delete(),
            KeyCode::Left => input.cursor = input.cursor.saturating_sub(1),
            KeyCode::Right => input.cursor = (input.cursor + 1).min(input.chars.len()),
            KeyCode::Home => input.cursor = 0,
            KeyCode::End => input.cursor = input.chars.len(),
            KeyCode::Char('u') if ctrl => {
                input.chars.clear();
                input.cursor = 0;
            }
            KeyCode::Char(ch) if !ctrl => input.insert(ch),
            _ => {}
        }
    }

    fn key_info(&mut self, key: KeyEvent) {
        let Modal::Info(info) = &mut self.modal else { return };
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('i') => self.modal = Modal::None,
            KeyCode::Up | KeyCode::Char('k') => info.scroll = info.scroll.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => info.scroll = info.scroll.saturating_add(1),
            KeyCode::PageUp => info.scroll = info.scroll.saturating_sub(6),
            KeyCode::PageDown => info.scroll = info.scroll.saturating_add(6),
            _ => {}
        }
    }

    fn key_compress(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let Modal::Compress(dialog) = &mut self.modal else { return };
        match key.code {
            KeyCode::Esc => self.modal = Modal::None,
            KeyCode::Enter => self.apply_compress(),
            KeyCode::Up | KeyCode::Tab => {
                self.compress_cycle(-1);
            }
            KeyCode::Down | KeyCode::BackTab => {
                self.compress_cycle(1);
            }
            KeyCode::Left => dialog.cursor = dialog.cursor.saturating_sub(1),
            KeyCode::Right => dialog.cursor = (dialog.cursor + 1).min(dialog.chars.len()),
            KeyCode::Home => dialog.cursor = 0,
            KeyCode::End => dialog.cursor = dialog.chars.len(),
            KeyCode::Backspace => {
                if dialog.cursor > 0 {
                    dialog.chars.remove(dialog.cursor - 1);
                    dialog.cursor -= 1;
                }
            }
            KeyCode::Delete => {
                if dialog.cursor < dialog.chars.len() {
                    dialog.chars.remove(dialog.cursor);
                }
            }
            KeyCode::Char('u') if ctrl => {
                dialog.chars.clear();
                dialog.cursor = 0;
            }
            KeyCode::Char(ch) if !ctrl => {
                dialog.chars.insert(dialog.cursor, ch);
                dialog.cursor += 1;
                dialog.error = None;
            }
            _ => {}
        }
    }

    // 音频转换小窗口的耳朵喵~ ↑↓ 换格式，Enter 开工
    fn key_convert(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => self.modal = Modal::None,
            KeyCode::Enter => self.apply_convert(),
            KeyCode::Up | KeyCode::Left | KeyCode::Tab | KeyCode::BackTab => self.convert_cycle(-1),
            KeyCode::Down | KeyCode::Right => self.convert_cycle(1),
            _ => {}
        }
    }

    fn key_search(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let Modal::Search(search) = &mut self.modal else { return };
        match key.code {
            KeyCode::Esc => self.modal = Modal::None,
            KeyCode::Enter => self.search_apply(),
            KeyCode::Tab => self.toggle_search_scope(),
            KeyCode::Up | KeyCode::Char('k') if !ctrl => self.search_move(-1),
            KeyCode::Down | KeyCode::Char('j') if !ctrl => self.search_move(1),
            KeyCode::PageUp => self.search_move(-8),
            KeyCode::PageDown => self.search_move(8),
            KeyCode::Home => search.selected = 0,
            KeyCode::End => search.selected = search.results.len().saturating_sub(1),
            KeyCode::Backspace => {
                if search.cursor > 0 {
                    search.chars.remove(search.cursor - 1);
                    search.cursor -= 1;
                }
                self.search_refresh();
            }
            KeyCode::Delete => {
                if search.cursor < search.chars.len() {
                    search.chars.remove(search.cursor);
                }
                self.search_refresh();
            }
            KeyCode::Left => search.cursor = search.cursor.saturating_sub(1),
            KeyCode::Right => search.cursor = (search.cursor + 1).min(search.chars.len()),
            KeyCode::Char('u') if ctrl => {
                search.chars.clear();
                search.cursor = 0;
                self.search_refresh();
            }
            KeyCode::Char(ch) if !ctrl => {
                search.chars.insert(search.cursor, ch);
                search.cursor += 1;
                self.search_refresh();
            }
            _ => {}
        }
    }

    fn key_multi_info(&mut self, key: KeyEvent) {
        let Modal::MultiInfo(info) = &mut self.modal else { return };
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('i') => self.modal = Modal::None,
            KeyCode::Up | KeyCode::Char('k') => info.scroll = info.scroll.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => info.scroll = info.scroll.saturating_add(1),
            KeyCode::PageUp => info.scroll = info.scroll.saturating_sub(8),
            KeyCode::PageDown => info.scroll = info.scroll.saturating_add(8),
            _ => {}
        }
    }

    fn key_bookmarks(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let Modal::Bookmarks(bookmarks) = &mut self.modal else { return };
        match key.code {
            KeyCode::Esc => self.modal = Modal::None,
            KeyCode::Enter => self.bookmark_apply(),
            KeyCode::Up | KeyCode::Char('k') if !ctrl => self.bookmark_move(-1),
            KeyCode::Down | KeyCode::Char('j') if !ctrl => self.bookmark_move(1),
            KeyCode::PageUp => self.bookmark_move(-8),
            KeyCode::PageDown => self.bookmark_move(8),
            KeyCode::Home => bookmarks.selected = 0,
            KeyCode::End => self.bookmark_move(10000),
            KeyCode::Backspace => {
                if bookmarks.cursor > 0 {
                    bookmarks.chars.remove(bookmarks.cursor - 1);
                    bookmarks.cursor -= 1;
                }
                bookmarks.selected = 0;
            }
            KeyCode::Delete => {
                if bookmarks.cursor < bookmarks.chars.len() {
                    bookmarks.chars.remove(bookmarks.cursor);
                }
                bookmarks.selected = 0;
            }
            KeyCode::Left => bookmarks.cursor = bookmarks.cursor.saturating_sub(1),
            KeyCode::Right => bookmarks.cursor = (bookmarks.cursor + 1).min(bookmarks.chars.len()),
            KeyCode::Char('u') if ctrl => {
                bookmarks.chars.clear();
                bookmarks.cursor = 0;
                bookmarks.selected = 0;
            }
            KeyCode::Char('d') if ctrl => self.bookmark_delete(),
            KeyCode::Char('t') if ctrl => self.bookmark_edit_category(),
            KeyCode::Char(ch) if !ctrl => {
                bookmarks.chars.insert(bookmarks.cursor, ch);
                bookmarks.cursor += 1;
                bookmarks.selected = 0;
            }
            _ => {}
        }
    }

    fn key_chmod(&mut self, key: KeyEvent) {
        let Modal::Chmod(chmod) = &mut self.modal else { return };
        match key.code {
            KeyCode::Esc => self.modal = Modal::None,
            KeyCode::Enter => self.chmod_apply(),
            KeyCode::Left => {
                if chmod.cursor % 3 > 0 {
                    chmod.cursor -= 1;
                }
            }
            KeyCode::Right => {
                if chmod.cursor % 3 < 2 {
                    chmod.cursor += 1;
                }
            }
            KeyCode::Up => chmod.cursor = chmod.cursor.saturating_sub(3),
            KeyCode::Down => chmod.cursor = (chmod.cursor + 3).min(8),
            KeyCode::Char(' ') => self.chmod_toggle(),
            KeyCode::Char('r') => self.chmod_toggle_recursive(),
            _ => {}
        }
    }

    // 批量重命名小窗口的耳朵喵~ 边写边看预览
    fn key_batch(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let Modal::Batch(dialog) = &mut self.modal else { return };
        match key.code {
            KeyCode::Esc => self.modal = Modal::None,
            KeyCode::Enter => self.batch_apply(),
            KeyCode::Backspace => {
                if dialog.cursor > 0 {
                    dialog.chars.remove(dialog.cursor - 1);
                    dialog.cursor -= 1;
                }
                self.batch_refresh();
            }
            KeyCode::Delete => {
                if dialog.cursor < dialog.chars.len() {
                    dialog.chars.remove(dialog.cursor);
                }
                self.batch_refresh();
            }
            KeyCode::Left => dialog.cursor = dialog.cursor.saturating_sub(1),
            KeyCode::Right => dialog.cursor = (dialog.cursor + 1).min(dialog.chars.len()),
            KeyCode::Home => dialog.cursor = 0,
            KeyCode::End => dialog.cursor = dialog.chars.len(),
            KeyCode::Char('u') if ctrl => {
                dialog.chars.clear();
                dialog.cursor = 0;
                self.batch_refresh();
            }
            KeyCode::Char(ch) if !ctrl => {
                dialog.chars.insert(dialog.cursor, ch);
                dialog.cursor += 1;
                self.batch_refresh();
            }
            _ => {}
        }
    }

    // 全屏帮助页的小耳朵喵~ 上下换分类，Tab 也换，左右顺便翻
    fn key_help(&mut self, key: KeyEvent) {
        let Modal::Help(help) = &mut self.modal else { return };
        let total = HELP_CATEGORIES;
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') | KeyCode::F(1) => self.modal = Modal::None,
            KeyCode::Up | KeyCode::Char('k') => {
                help.category = (help.category + total - 1) % total;
                help.scroll = 0;
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                help.category = (help.category + 1) % total;
                help.scroll = 0;
            }
            KeyCode::BackTab => {
                help.category = (help.category + total - 1) % total;
                help.scroll = 0;
            }
            KeyCode::Home | KeyCode::Char('g') => help.category = 0,
            KeyCode::End | KeyCode::Char('G') => help.category = total - 1,
            KeyCode::PageUp => help.scroll = help.scroll.saturating_sub(4),
            KeyCode::PageDown => help.scroll = help.scroll.saturating_add(4),
            _ => {}
        }
    }

    pub fn on_paste(&mut self, text: &str) {
        match &mut self.modal {
            Modal::Input(input) => {
                for ch in text.chars().filter(|ch| *ch != '\n' && *ch != '\r') {
                    input.insert(ch);
                }
            }
            Modal::Compress(dialog) => {
                for ch in text.chars().filter(|ch| *ch != '\n' && *ch != '\r') {
                    dialog.chars.insert(dialog.cursor, ch);
                    dialog.cursor += 1;
                }
                dialog.error = None;
            }
            Modal::Search(_) => {
                let chars: Vec<char> = text.chars().filter(|ch| *ch != '\n' && *ch != '\r').collect();
                if let Modal::Search(search) = &mut self.modal {
                    for ch in chars {
                        search.chars.insert(search.cursor, ch);
                        search.cursor += 1;
                    }
                }
                self.search_refresh();
            }
            Modal::Bookmarks(_) => {
                let chars: Vec<char> = text.chars().filter(|ch| *ch != '\n' && *ch != '\r').collect();
                if let Modal::Bookmarks(bookmarks) = &mut self.modal {
                    for ch in chars {
                        bookmarks.chars.insert(bookmarks.cursor, ch);
                        bookmarks.cursor += 1;
                    }
                    bookmarks.selected = 0;
                }
            }
            _ => {}
        }
    }
}
