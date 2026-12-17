// 鼠标和触屏的小肉垫喵~ 点按、双击、滚轮都接住
use crate::state::*;
use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Position;
use std::time::{Duration, Instant};

impl App {
    pub fn on_mouse(&mut self, mouse: MouseEvent) {
        let pos = Position::new(mouse.column, mouse.row);
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                let hit = self.hits.iter().rev().find(|(rect, _)| rect.contains(pos)).map(|(_, hit)| *hit);
                if let Some(hit) = hit {
                    self.on_hit(hit);
                } else if matches!(
                    self.modal,
                    Modal::Menu(_)
                        | Modal::Help(_)
                        | Modal::Info(_)
                        | Modal::Search(_)
                        | Modal::MultiInfo(_)
                        | Modal::Bookmarks(_)
                        | Modal::Batch(_)
                ) {
                    self.modal = Modal::None;
                } else if matches!(self.modal, Modal::None) {
                    if let Some(index) = self.pane_areas.iter().position(|rect| rect.contains(pos)) {
                        self.active = index;
                    }
                }
            }
            MouseEventKind::Down(MouseButton::Right) => {
                if !matches!(self.modal, Modal::None) {
                    return;
                }
                if let Some(index) = self.pane_areas.iter().position(|rect| rect.contains(pos)) {
                    self.active = index;
                }
                if let Some(Hit::Row(pane, row)) = self
                    .hits
                    .iter()
                    .rev()
                    .find(|(rect, _)| rect.contains(pos))
                    .map(|(_, hit)| *hit)
                {
                    self.active = pane;
                    self.panes[pane].set_cursor(row);
                }
                if self.pane_areas.iter().any(|rect| rect.contains(pos)) {
                    self.open_menu();
                }
            }
            MouseEventKind::ScrollUp => self.on_scroll(pos, -3),
            MouseEventKind::ScrollDown => self.on_scroll(pos, 3),
            _ => {}
        }
    }

    fn on_scroll(&mut self, pos: Position, delta: isize) {
        if matches!(self.modal, Modal::Compress(_)) {
            self.compress_cycle(delta.signum() as isize);
            return;
        }
        match &mut self.modal {
            Modal::None => {
                if let Some(index) = self.pane_areas.iter().position(|rect| rect.contains(pos)) {
                    self.active = index;
                }
                self.panes[self.active].cursor_by(delta);
            }
            Modal::Menu(_) => self.menu_vertical(delta.signum() as isize),
            Modal::Settings(_) => self.settings_move(delta.signum() as isize),
            Modal::Conflict(c) => {
                let total = CONFLICT_CHOICES.len() as isize;
                c.cursor = ((c.cursor as isize + delta.signum() as isize + total) % total) as usize;
            }
            Modal::Help(help) => {
                let total = HELP_CATEGORIES;
                let step = delta.signum() as isize;
                help.category = ((help.category as isize + step + total as isize) % total as isize) as usize;
                help.scroll = 0;
            }
            Modal::Info(info) => {
                info.scroll = info.scroll.saturating_add_signed(delta.clamp(-1, 1) as i16);
            }
            Modal::Search(_) => self.search_move(delta.signum() as isize),
            Modal::MultiInfo(info) => {
                info.scroll = info.scroll.saturating_add_signed(delta.clamp(-1, 1) as i16);
            }
            Modal::Bookmarks(_) => self.bookmark_move(delta.signum() as isize),
            Modal::Compress(_) => {}
            _ => {}
        }
    }

    fn on_hit(&mut self, hit: Hit) {
        match hit {
            Hit::Hint(Hint::Search) => self.open_search(),
            Hit::Hint(Hint::Bookmarks) => self.open_bookmarks(),
            Hit::Hint(Hint::Menu) => self.open_menu(),
            Hit::Hint(Hint::Settings) => self.open_settings(),
            Hit::Hint(Hint::Help) => self.modal = Modal::Help(HelpModal::default()),
            Hit::Hint(Hint::Quit) => self.quit = true,
            Hit::Parent(pane) => {
                self.active = pane;
                self.go_parent();
            }
            Hit::Row(pane, row) => {
                self.active = pane;
                self.panes[pane].set_cursor(row);
                let now = Instant::now();
                let double = self.click.is_some_and(|(then, p, r)| {
                    p == pane && r == row && now.duration_since(then) < Duration::from_millis(650)
                });
                if double {
                    self.click = None;
                    self.open_current();
                } else {
                    self.click = Some((now, pane, row));
                }
            }
            Hit::MenuItem(index) => {
                if let Modal::Menu(menu) = &mut self.modal {
                    menu.cursor = index.min(menu.entries.len().saturating_sub(1));
                }
                self.activate_menu();
            }
            Hit::SettingsCategory(index) => self.settings_select_category(index),
            Hit::HelpCategory(index) => {
                if let Modal::Help(help) = &mut self.modal {
                    help.category = index.min(HELP_CATEGORIES - 1);
                    help.scroll = 0;
                }
            }
            Hit::SettingsRow(index) => self.settings_select_option(index),
            Hit::Conflict(index) => self.conflict_apply(index),
            Hit::Confirm(yes) => self.delete_apply(yes),
            Hit::CreateMode(dir) => self.set_create_mode(dir),
            Hit::BatchApply => self.batch_apply(),
            Hit::BatchCancel => self.modal = Modal::None,
            Hit::CompressFormat(index) => {
                let all = crate::archive::CompressFormat::ALL;
                if let Modal::Compress(dialog) = &mut self.modal {
                    dialog.format = all[index.min(all.len() - 1)];
                    dialog.error = None;
                }
            }
            Hit::CompressStart => self.apply_compress(),
            Hit::CompressCancel => self.modal = Modal::None,
            Hit::InfoClose => self.modal = Modal::None,
            Hit::InputSubmit => self.input_submit(),
            Hit::InputCancel => self.modal = Modal::None,
            Hit::SearchRow(index) => self.search_select(index),
            Hit::SearchScope(recursive) => self.set_search_scope(recursive),
            Hit::Bookmark(index) => self.bookmark_select_index(index),
        }
    }
}
