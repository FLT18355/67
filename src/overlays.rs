// 悬浮卡片喵~ 居中的双列操作菜单和帮助小抄
use crate::dialogs;
use crate::state::*;
use crate::theme::Theme;
use crate::ui::{centered, dialog_block, shadow};
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

pub use crate::settings_view::draw_settings;

pub fn draw_modal(f: &mut Frame, app: &mut App, area: Rect, theme: Theme) {
    match &app.modal {
        Modal::None | Modal::Settings(_) => {}
        Modal::Menu(menu) => {
            let pane = &app.panes[app.active];
            let count = if pane.selected.is_empty() {
                usize::from(pane.current().is_some())
            } else {
                pane.selected.len()
            };
            draw_menu(f, menu, count, area, theme, &mut app.hits);
        }
        Modal::Confirm(confirm) => dialogs::draw_confirm(f, confirm, area, theme, &mut app.hits),
        Modal::Conflict(conflict) => dialogs::draw_conflict(f, conflict, area, theme, &mut app.hits),
        Modal::Input(input) => dialogs::draw_input(f, input, area, theme),
        Modal::Help { scroll } => draw_help(f, *scroll, area, theme),
    }
}

fn draw_menu(
    f: &mut Frame,
    menu: &Menu,
    count: usize,
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let rows = menu.rows();
    let width = 76u16.min(area.width.saturating_sub(4)).max(30);
    let height = (rows as u16 + 3).min(area.height.saturating_sub(2)).max(5);
    let rect = centered(area, width, height);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let title = format!("操作菜单 · {count} 个目标");
    let block = dialog_block(&title, theme, theme.accent);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.width < 20 || inner.height < 2 {
        return;
    }

    let cols = Menu::COLUMNS;
    let col_width = inner.width / cols as u16;
    let visible_rows = (inner.height as usize).saturating_sub(1).min(rows);
    for row in 0..visible_rows {
        for col in 0..cols {
            let index = row * cols + col;
            if index >= menu.entries.len() {
                break;
            }
            let entry = &menu.entries[index];
            let cell_width = if col + 1 == cols { inner.width - col_width * col as u16 } else { col_width.saturating_sub(1) };
            let cell = Rect::new(inner.x + col as u16 * col_width, inner.y + row as u16, cell_width, 1);
            let selected = index == menu.cursor;
            if selected {
                f.render_widget(Block::new().style(Style::new().bg(theme.accent)), cell);
            }
            let enabled = entry.enabled;
            let fg = if selected {
                theme.base
            } else if enabled {
                theme.text
            } else {
                theme.overlay
            };
            let style = Style::new()
                .fg(fg)
                .add_modifier(if selected { Modifier::BOLD } else { Modifier::empty() });
            let label = format!(" {} {}", entry.action.glyph(), entry.action.label());
            f.render_widget(
                Paragraph::new(Span::styled(label, style)).style(Style::new().bg(if selected { theme.accent } else { theme.surface0 })),
                Rect::new(cell.x, cell.y, cell.width.saturating_sub(4), 1),
            );
            f.render_widget(
                Paragraph::new(entry.action.key())
                    .alignment(Alignment::Right)
                    .style(Style::new().fg(if selected { theme.base } else { theme.overlay }).bg(if selected { theme.accent } else { theme.surface0 })),
                Rect::new(cell.right().saturating_sub(3), cell.y, 2, 1),
            );
            hits.push((cell, Hit::MenuItem(index)));
        }
    }

    let hint = Line::from(vec![
        Span::styled("  ↑↓←→", Style::new().fg(theme.accent)),
        Span::styled(" 选择   ", Style::new().fg(theme.overlay)),
        Span::styled("Enter", Style::new().fg(theme.accent)),
        Span::styled(" 执行   ", Style::new().fg(theme.overlay)),
        Span::styled("Esc", Style::new().fg(theme.accent)),
        Span::styled(" 关闭 ", Style::new().fg(theme.overlay)),
    ])
    .alignment(Alignment::Center);
    if (inner.height as usize) > rows {
        f.render_widget(Paragraph::new(hint).style(Style::new().bg(theme.surface0)), Rect::new(inner.x, inner.y + rows as u16, inner.width, 1));
    }
}

const HELP: [(&str, &str); 19] = [
    ("↑↓ / jk", "上下浏览"),
    ("Enter / l", "编辑文件、进入文件夹"),
    ("Backspace / h", "回到上级目录"),
    ("Tab / ← →", "切换左右窗格"),
    ("Space", "选中并向下移动"),
    ("a", "全选 / 全不选"),
    ("m / 右键", "居中操作菜单"),
    ("n / t", "新建文件夹 / 文件"),
    ("r", "重命名"),
    ("d", "删除"),
    ("x", "交给系统程序打开"),
    ("e / E", "解压到当前 / 对面窗格"),
    ("z", "压缩为 tar.gz"),
    ("F2 / ,", "全屏双栏设置"),
    ("F5 / Ctrl+r", "刷新"),
    ("Esc", "清空选择 / 关闭弹窗"),
    ("q / Ctrl+c", "退出 67"),
    ("鼠标 / 触屏", "单击选择，双击打开"),
    ("滚轮", "上下浏览窗格"),
];

fn draw_help(f: &mut Frame, scroll: u16, area: Rect, theme: Theme) {
    let width = 64u16.min(area.width.saturating_sub(4)).max(24);
    let height = (HELP.len() as u16 + 4).min(area.height.saturating_sub(2)).max(5);
    let rect = centered(area, width, height);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let foot = Line::from(" ↑↓ 滚动 · Esc 关闭 ")
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.overlay));
    let block = dialog_block("帮助 · 小抄", theme, theme.accent).title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height == 0 {
        return;
    }
    let visible = inner.height as usize;
    let start = (scroll as usize).min(HELP.len().saturating_sub(visible));
    let mut lines = Vec::with_capacity(visible);
    for (key, desc) in HELP.iter().skip(start).take(visible) {
        lines.push(Line::from(vec![
            Span::styled(format!("  {key:<14}"), Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(*desc, Style::new().fg(theme.text)),
        ]));
    }
    f.render_widget(Paragraph::new(lines).style(Style::new().bg(theme.surface0)), inner);
}
