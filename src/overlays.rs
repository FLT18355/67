// 悬浮卡片喵~ 居中的双列操作菜单和帮助小抄
use crate::dialogs;
use crate::popups;
use crate::state::*;
use crate::theme::Theme;
use crate::ui::{centered, dialog_block, fit_path, pretty_path, shadow};
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

pub use crate::settings_view::draw_settings;

pub fn draw_modal(f: &mut Frame, app: &mut App, area: Rect, theme: Theme) {
    match &app.modal {
        Modal::None | Modal::Settings(_) => {}
        Modal::Menu(menu) => {
            let pane = &app.panes[app.active];
            let targets = pane.selected_paths();
            let count = if targets.is_empty() {
                usize::from(pane.current().is_some())
            } else {
                targets.len()
            };
            let primary = targets
                .first()
                .and_then(|path| path.file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .or_else(|| pane.current().map(|entry| entry.name.clone()))
                .unwrap_or_else(|| "空目录".into());
            let path = pretty_path(&pane.path);
            draw_menu(f, menu, count, &primary, &path, area, theme, &mut app.hits);
        }
        Modal::Confirm(confirm) => dialogs::draw_confirm(f, confirm, area, theme, &mut app.hits),
        Modal::Conflict(conflict) => dialogs::draw_conflict(f, conflict, area, theme, &mut app.hits),
        Modal::Input(input) => dialogs::draw_input(f, input, area, theme, &mut app.hits),
        Modal::Info(info) => popups::draw_info(f, info, area, theme, &mut app.hits),
        Modal::Compress(dialog) => popups::draw_compress(f, dialog, area, theme, &mut app.hits),
        Modal::Help { scroll } => draw_help(f, *scroll, area, theme),
    }
}

fn draw_menu(
    f: &mut Frame,
    menu: &Menu,
    count: usize,
    primary: &str,
    path: &str,
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let rows = menu.rows();
    let width = 88u16.min(area.width.saturating_sub(4)).max(40);
    let height = (rows as u16 + 8).min(area.height.saturating_sub(2)).max(9);
    let rect = centered(area, width, height);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let foot = Line::from(vec![
        Span::styled(" ↑↓←→ ", Style::new().fg(theme.accent)),
        Span::styled("移动  ", Style::new().fg(theme.overlay)),
        Span::styled("Enter ", Style::new().fg(theme.accent)),
        Span::styled("执行  ", Style::new().fg(theme.overlay)),
        Span::styled("Esc ", Style::new().fg(theme.accent)),
        Span::styled("关闭 ", Style::new().fg(theme.overlay)),
    ])
    .alignment(Alignment::Right);
    let title = format!("操作中心 · {count} 个目标");
    let block = dialog_block(&title, theme, theme.accent).title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.width < 40 || inner.height < 10 || rows == 0 {
        return;
    }

    let hero = Rect::new(inner.x, inner.y, inner.width, 3);
    f.render_widget(Block::new().style(Style::new().bg(theme.base)), hero);
    f.render_widget(
        Paragraph::new(vec![
            Line::from(vec![
                Span::styled(" ✦ ", Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
                Span::styled(
                    fit_path(primary, hero.width.saturating_sub(12)),
                    Style::new().fg(theme.text).add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("   {count} 项"), Style::new().fg(theme.accent2)),
            ]),
            Line::from(Span::styled(format!("   {path}"), Style::new().fg(theme.overlay))),
        ])
        .style(Style::new().bg(theme.base)),
        hero,
    );

    let panel_y = hero.bottom();
    let panel_height = inner.height.saturating_sub(3);
    if panel_height < 4 {
        return;
    }
    let gap = 1u16;
    let half = inner.width.saturating_sub(gap) / 2;
    let panels = [
        (Rect::new(inner.x, panel_y, half, panel_height), 0usize, "文件操作", "\u{f0c5}"),
        (Rect::new(inner.x + half + gap, panel_y, inner.width.saturating_sub(half + gap), panel_height), 1usize, "创建与工具", "\u{f085}"),
    ];
    for (panel, col, label, icon) in panels {
        let border = if menu.column() == col { theme.accent } else { theme.surface1 };
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(border))
            .style(Style::new().bg(theme.base))
            .title_top(Line::from(vec![
                Span::raw(" "),
                Span::styled(format!("{icon} "), Style::new().fg(theme.accent2)),
                Span::styled(label, Style::new().fg(theme.subtext).add_modifier(Modifier::BOLD)),
                Span::raw(" "),
            ]));
        let pinner = block.inner(panel);
        f.render_widget(block, panel);
        if pinner.width < 12 || pinner.height == 0 {
            continue;
        }
        let visible = (pinner.height as usize).min(rows);
        for row in 0..visible {
            let index = row * Menu::COLUMNS + col;
            if index >= menu.entries.len() {
                break;
            }
            let entry = &menu.entries[index];
            let cell = Rect::new(pinner.x, pinner.y + row as u16, pinner.width, 1);
            let selected = index == menu.cursor;
            let bg = if selected { theme.surface2 } else { theme.base };
            f.render_widget(Block::new().style(Style::new().bg(bg)), cell);
            if selected {
                f.render_widget(
                    Paragraph::new(Span::styled("▌", Style::new().fg(theme.accent)))
                        .style(Style::new().bg(bg)),
                    Rect::new(cell.x, cell.y, 1, 1),
                );
            }
            let enabled = entry.enabled;
            let label_fg = if !enabled {
                theme.overlay
            } else if selected {
                theme.accent
            } else {
                theme.text
            };
            let icon_fg = if !enabled { theme.surface2 } else { action_color(entry.action, theme) };
            f.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::raw(" "),
                    Span::styled(format!("{} ", entry.action.glyph()), Style::new().fg(icon_fg)),
                    Span::styled(
                        entry.action.label(),
                        Style::new()
                            .fg(label_fg)
                            .add_modifier(if selected { Modifier::BOLD } else { Modifier::empty() }),
                    ),
                ]))
                .style(Style::new().bg(bg)),
                Rect::new(cell.x + 1, cell.y, cell.width.saturating_sub(5), 1),
            );
            if enabled {
                f.render_widget(
                    Paragraph::new(Span::styled(
                        entry.action.key(),
                        Style::new()
                            .fg(if selected { theme.accent2 } else { theme.overlay })
                            .add_modifier(if selected { Modifier::BOLD } else { Modifier::empty() }),
                    ))
                    .alignment(Alignment::Right)
                    .style(Style::new().bg(bg)),
                    Rect::new(cell.right().saturating_sub(4), cell.y, 3, 1),
                );
            }
            hits.push((cell, Hit::MenuItem(index)));
        }
    }
}

fn action_color(action: MenuAction, theme: Theme) -> Color {
    match action {
        MenuAction::Open | MenuAction::New => theme.green,
        MenuAction::SystemOpen => theme.blue,
        MenuAction::Detail => theme.teal,
        MenuAction::Copy | MenuAction::Move => theme.blue,
        MenuAction::Rename => theme.yellow,
        MenuAction::Delete | MenuAction::Quit => theme.red,
        MenuAction::ExtractHere | MenuAction::ExtractOther | MenuAction::Compress => theme.peach,
        MenuAction::Parent | MenuAction::Refresh => theme.accent2,
        MenuAction::SelectAll => theme.accent,
        MenuAction::Settings => theme.accent2,
    }
}

const HELP: [(&str, &str); 20] = [
    ("↑↓ / jk", "上下浏览"),
    ("Enter / l", "编辑文件、进入文件夹"),
    ("Backspace / h", "回到上级目录"),
    ("Tab / ← →", "切换左右窗格"),
    ("Space", "选中并向下移动"),
    ("a", "全选 / 全不选"),
    ("m / 右键", "居中操作菜单"),
    ("n / t", "批量新建文件夹 / 文件"),
    ("i", "单个文件 / 文件夹的详细信息"),
    ("r", "重命名"),
    ("d", "删除"),
    ("x", "交给系统程序打开"),
    ("e / E", "解压到当前 / 对面窗格"),
    ("z", "打开压缩设置（多格式）"),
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
