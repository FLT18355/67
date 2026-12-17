// 悬浮卡片喵~ 居中的双列操作菜单，外加整屏接管的分类帮助页
use crate::dialogs;
use crate::fsx;
use crate::popups;
use crate::state::*;
use crate::theme::Theme;
use crate::ui::{centered, dialog_block, fit_path, pretty_path, shadow};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

pub use crate::settings_view::draw_settings;

pub fn draw_modal(f: &mut Frame, app: &mut App, area: Rect, theme: Theme) {
    match &app.modal {
        Modal::None | Modal::Settings(_) | Modal::Help(_) => {}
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
            let path = pane.display_path();
            draw_menu(f, menu, count, &primary, &path, area, theme, &mut app.hits);
        }
        Modal::Confirm(confirm) => dialogs::draw_confirm(f, confirm, area, theme, &mut app.hits),
        Modal::Conflict(conflict) => dialogs::draw_conflict(f, conflict, area, theme, &mut app.hits),
        Modal::Input(input) => dialogs::draw_input(f, input, area, theme, &mut app.hits),
        Modal::Info(info) => popups::draw_info(f, info, area, theme, &mut app.hits, &mut app.dir_sizes),
        Modal::Compress(dialog) => popups::draw_compress(f, dialog, area, theme, &mut app.hits),
        Modal::Search(search) => draw_search(f, search, &app.settings.icons, area, theme, &mut app.hits),
        Modal::MultiInfo(info) => popups::draw_multi_info(f, info, area, theme, &mut app.hits),
        Modal::Bookmarks(bookmarks) => {
            draw_bookmarks(f, bookmarks, &app.settings.bookmarks, area, theme, &mut app.hits)
        }
        Modal::Chmod(chmod) => popups::draw_chmod(f, chmod, area, theme, &mut app.hits),
        Modal::Batch(dialog) => popups::draw_batch(f, dialog, area, theme, &mut app.hits),
        Modal::Convert(dialog) => popups::draw_convert(f, dialog, area, theme, &mut app.hits),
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
    let shown_rows = rows.min(Menu::VISIBLE_ROWS);
    let width = 88u16.min(area.width.saturating_sub(4)).max(40);
    // 菜单高度只围着看得见的五行算，再多也不怕超屏啦喵~
    let height = (shown_rows as u16 + 7)
        .min(area.height.saturating_sub(2))
        .max(9)
        .min(area.height);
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
    if inner.width < 40 || inner.height < 6 || rows == 0 {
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
    if panel_height < 3 {
        return;
    }
    // 面板里真正能放菜单项的行数，最多五行（十项）喵~
    let panel_inner = panel_height.saturating_sub(2) as usize;
    let visible_rows = panel_inner.min(Menu::VISIBLE_ROWS).min(rows);
    if visible_rows == 0 {
        return;
    }
    // 跟着光标滚动，让它一直落在看得见的范围里喵~
    let cursor_row = menu.row();
    let offset = cursor_row
        .saturating_sub(visible_rows.saturating_sub(1))
        .min(rows.saturating_sub(visible_rows));
    let gap = 1u16;
    let half = inner.width.saturating_sub(gap) / 2;
    let panels = [
        (Rect::new(inner.x, panel_y, half, panel_height), 0usize, "文件操作", "\u{f0c5}"),
        (Rect::new(inner.x + half + gap, panel_y, inner.width.saturating_sub(half + gap), panel_height), 1usize, "创建与工具", "\u{f085}"),
    ];
    for (panel, col, label, icon) in panels {
        let border = if menu.column() == col { theme.surface2 } else { theme.surface1 };
        // 上面或者下面还有藏起来的小按钮，就在面板底边提醒一下喵~
        let col_total = menu.entries.iter().enumerate().filter(|(i, _)| i % Menu::COLUMNS == col).count();
        let above = offset.min(col_total);
        let below = col_total.saturating_sub(offset + visible_rows);
        let mut hints = Vec::new();
        if above > 0 {
            hints.push(Span::styled(format!(" ↑ {above} 项 "), Style::new().fg(theme.accent2)));
        }
        if below > 0 {
            hints.push(Span::styled(format!(" ↓ {below} 项 "), Style::new().fg(theme.accent)));
        }
        let mut block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(border))
            .style(Style::new().bg(theme.base))
            .title_top(Line::from(vec![
                Span::raw(" "),
                Span::styled(format!("{icon} "), Style::new().fg(theme.accent2)),
                Span::styled(label, Style::new().fg(theme.subtext).add_modifier(Modifier::BOLD)),
                Span::raw(" "),
            ]));
        if !hints.is_empty() {
            block = block.title_bottom(Line::from(hints).alignment(Alignment::Right));
        }
        let pinner = block.inner(panel);
        f.render_widget(block, panel);
        if pinner.width < 12 || pinner.height == 0 {
            continue;
        }
        let visible = (pinner.height as usize).min(visible_rows);
        for row in 0..visible {
            let data_row = offset + row;
            let index = data_row * Menu::COLUMNS + col;
            if index >= menu.entries.len() {
                break;
            }
            let entry = &menu.entries[index];
            let cell = Rect::new(pinner.x, pinner.y + row as u16, pinner.width, 1);
            let selected = index == menu.cursor;
            let bg = if selected { theme.surface0 } else { theme.base };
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
        MenuAction::View | MenuAction::Chmod => theme.accent2,
        MenuAction::Bookmarks | MenuAction::BookmarkAdd => theme.teal,
        MenuAction::SystemOpen => theme.blue,
        MenuAction::Detail => theme.teal,
        MenuAction::Copy | MenuAction::Move => theme.blue,
        MenuAction::Rename | MenuAction::BatchRename => theme.yellow,
        MenuAction::Delete | MenuAction::Quit => theme.red,
        MenuAction::ExtractHere | MenuAction::ExtractOther | MenuAction::Compress => theme.peach,
        MenuAction::Convert => theme.teal,
        MenuAction::SelectAll => theme.accent,
        MenuAction::Settings => theme.accent2,
    }
}

// 帮助页的七个分类喵~ 一页一类，不挤在一起
struct HelpGroup {
    icon: &'static str,
    name: &'static str,
    sub: &'static str,
    color: u8,
    items: &'static [(&'static str, &'static str)],
}

const HELP_GROUPS: [HelpGroup; HELP_CATEGORIES] = [
    HelpGroup {
        icon: "\u{f0af}",
        name: "浏览导航",
        sub: "移动光标、进出目录",
        color: 1,
        items: &[
            ("↑↓ / jk", "上下一行"),
            ("PageUp / PageDown", "快速翻页"),
            ("Home / End", "直达首项 / 末项"),
            ("Enter / l", "打开文件、进入文件夹或压缩包"),
            ("Backspace / h", "回到上级目录、离开压缩包"),
            ("Tab / ← →", "切换左右窗格"),
        ],
    },
    HelpGroup {
        icon: "\u{f0c8}",
        name: "选择标记",
        sub: "选中、排序与复制",
        color: 2,
        items: &[
            ("Space", "选中当前项并向下移动"),
            ("a", "全选 / 取消全选"),
            ("s", "轮换排序（名称 / 大小 / 时间）"),
            ("y", "把选中项路径复制到剪贴板"),
        ],
    },
    HelpGroup {
        icon: "\u{f0c5}",
        name: "文件操作",
        sub: "改名、删除与查看",
        color: 3,
        items: &[
            ("m / 右键", "居中操作菜单（20 个按钮一屏）"),
            ("n / t", "批量新建文件夹 / 文件"),
            ("r", "重命名"),
            ("R", "批量重命名（{} 模式，可实时预览）"),
            ("d", "删除（设置里能关掉确认）"),
            ("i", "详细信息，文件夹会递归数大小"),
            ("p", "编辑权限位（rwx，可递归）"),
            ("x", "交给系统程序打开"),
        ],
    },
    HelpGroup {
        icon: "\u{f410}",
        name: "压缩媒体",
        sub: "解压、压缩与看图",
        color: 4,
        items: &[
            ("e / E", "解压到当前窗格 / 对面窗格"),
            ("z", "打开压缩设置（tar / zip / 7z）"),
            ("A", "转音频格式（需要 ffmpeg）"),
            ("v", "全屏看图（Kitty / Chafa）"),
            ("Enter", "进入压缩包内部浏览"),
        ],
    },
    HelpGroup {
        icon: "\u{f002}",
        name: "搜索书签",
        sub: "找东西与收藏",
        color: 5,
        items: &[
            ("/", "按名称搜索，默认只搜当前目录"),
            ("搜索中 Tab", "切换当前目录 / 递归搜索范围"),
            ("b", "打开书签浮窗"),
            ("B", "把当前目录或选中项收藏"),
            ("书签里 Ctrl+t", "改分类"),
            ("书签里 Ctrl+d", "删除书签"),
        ],
    },
    HelpGroup {
        icon: "\u{f013}",
        name: "界面退出",
        sub: "设置、刷新与离开",
        color: 6,
        items: &[
            ("F2 / ,", "全屏双栏设置"),
            ("F5 / Ctrl+r", "刷新两个窗格"),
            ("F1 / ?", "打开本帮助页"),
            ("Esc", "清空选择 / 关闭弹窗"),
            ("q / Ctrl+c", "退出 67"),
        ],
    },
    HelpGroup {
        icon: "\u{f245}",
        name: "鼠标触屏",
        sub: "点按与滚轮",
        color: 7,
        items: &[
            ("单击", "选中那一项"),
            ("双击", "直接打开"),
            ("右键", "打开操作菜单"),
            ("滚轮", "上下浏览窗格"),
            ("点分类", "跳到对应的帮助页"),
        ],
    },
];

/// 七个分类各配一种颜色，翻起来有点小花样喵~
fn help_color(theme: Theme, slot: u8) -> Color {
    match slot % 7 {
        0 => theme.accent,
        1 => theme.accent2,
        2 => theme.yellow,
        3 => theme.green,
        4 => theme.teal,
        5 => theme.blue,
        _ => theme.peach,
    }
}

pub fn draw_help(f: &mut Frame, help: HelpModal, area: Rect, theme: Theme, hits: &mut Vec<(Rect, Hit)>) {
    // 全屏铺底，跟设置页一个气质喵~
    f.render_widget(Block::new().style(Style::new().bg(theme.base).fg(theme.text)), area);
    let parts = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(6),
        Constraint::Length(1),
    ])
    .split(area);
    draw_help_top(f, parts[0], theme);
    draw_help_bottom(f, parts[2], theme);

    let outer = Rect::new(
        parts[1].x + 2,
        parts[1].y,
        parts[1].width.saturating_sub(4),
        parts[1].height,
    );
    if outer.width < 44 || outer.height < 8 {
        return;
    }
    let sidebar = 24u16.min(outer.width / 3).max(18);
    let cols = Layout::horizontal([
        Constraint::Length(sidebar),
        Constraint::Length(1),
        Constraint::Min(24),
    ])
    .split(outer);
    draw_help_sidebar(f, cols[0], help, theme, hits);
    draw_help_body(f, cols[2], help, theme);
}

fn draw_help_top(f: &mut Frame, area: Rect, theme: Theme) {
    let line = Line::from(vec![
        Span::raw(" "),
        Span::styled("\u{f059} ", Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled(BRAND, Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled(" 帮助 · 小抄", Style::new().fg(theme.text).add_modifier(Modifier::BOLD)),
        Span::styled(format!("  v{}", VERSION.trim_start_matches('v')), Style::new().fg(theme.overlay)),
    ]);
    f.render_widget(Paragraph::new(line).style(Style::new().bg(theme.mantle)), area);
    let right = Line::from(vec![
        Span::styled("F1 / ? ", Style::new().fg(theme.surface2)),
        Span::styled("返回  ", Style::new().fg(theme.overlay)),
    ])
    .alignment(Alignment::Right);
    f.render_widget(Paragraph::new(right).style(Style::new().bg(theme.mantle)), area);
}

fn draw_help_bottom(f: &mut Frame, area: Rect, theme: Theme) {
    let line = Line::from(vec![
        Span::raw(" "),
        Span::styled("↑↓ / Tab ", Style::new().fg(theme.accent2)),
        Span::styled("换分类   ", Style::new().fg(theme.overlay)),
        Span::styled("PgUp / PgDn ", Style::new().fg(theme.accent2)),
        Span::styled("滚动   ", Style::new().fg(theme.overlay)),
        Span::styled("Esc ", Style::new().fg(theme.accent2)),
        Span::styled("关闭", Style::new().fg(theme.overlay)),
    ])
    .alignment(Alignment::Center);
    f.render_widget(Paragraph::new(line).style(Style::new().bg(theme.mantle)), area);
}

fn draw_help_sidebar(
    f: &mut Frame,
    area: Rect,
    help: HelpModal,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.surface1))
        .style(Style::new().bg(theme.mantle))
        .title_top(Line::from(vec![
            Span::raw(" "),
            Span::styled("\u{f0ca} ", Style::new().fg(theme.accent)),
            Span::styled("分类", Style::new().fg(theme.text).add_modifier(Modifier::BOLD)),
            Span::raw(" "),
        ]));
    let inner = block.inner(area);
    f.render_widget(block, area);
    if inner.height < 2 {
        return;
    }

    for (index, group) in HELP_GROUPS.iter().enumerate() {
        let y = inner.y + index as u16 * 2;
        if y + 2 > inner.bottom() {
            break;
        }
        let rect = Rect::new(inner.x, y, inner.width, 2);
        let selected = index == help.category;
        let bg = if selected { theme.surface0 } else { theme.mantle };
        let tint = help_color(theme, group.color);
        f.render_widget(Block::new().style(Style::new().bg(bg)), rect);
        let bar = if selected { "\u{258c}" } else { " " };
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(format!(" {bar}"), Style::new().fg(tint)),
                Span::styled(
                    format!("{}  ", group.icon),
                    Style::new().fg(if selected { tint } else { theme.overlay }),
                ),
                Span::styled(
                    group.name,
                    if selected {
                        Style::new().fg(tint).add_modifier(Modifier::BOLD)
                    } else {
                        Style::new().fg(theme.text)
                    },
                ),
            ]))
            .style(Style::new().bg(bg)),
            Rect::new(rect.x, rect.y, rect.width, 1),
        );
        f.render_widget(
            Paragraph::new(Span::styled(
                format!("    {}", group.sub),
                Style::new().fg(if selected { theme.subtext } else { theme.overlay }),
            ))
            .style(Style::new().bg(bg)),
            Rect::new(rect.x, rect.y + 1, rect.width, 1),
        );
        hits.push((rect, Hit::HelpCategory(index)));
    }
}

fn draw_help_body(f: &mut Frame, area: Rect, help: HelpModal, theme: Theme) {
    let index = help.category.min(HELP_GROUPS.len() - 1);
    let group = &HELP_GROUPS[index];
    let tint = help_color(theme, group.color);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.surface1))
        .style(Style::new().bg(theme.base))
        .title_top(Line::from(vec![
            Span::raw(" "),
            Span::styled(format!("{} ", group.icon), Style::new().fg(tint)),
            Span::styled(group.name, Style::new().fg(theme.text).add_modifier(Modifier::BOLD)),
            Span::styled(format!("  {} 条", group.items.len()), Style::new().fg(theme.overlay)),
            Span::raw(" "),
        ]))
        .title_bottom(
            Line::from(format!(" 第 {} / {} 类 ", index + 1, HELP_GROUPS.len()))
                .alignment(Alignment::Right)
                .style(Style::new().fg(theme.overlay)),
        );
    let inner = block.inner(area);
    f.render_widget(block, area);
    if inner.height < 6 || inner.width < 30 {
        return;
    }

    // 小抄做成卡片喵~ 宽就两列、窄就一列，别把字挤扁
    const CARD_H: u16 = 2;
    const GAP: u16 = 2;
    let pad = 2u16;
    let usable = inner.width.saturating_sub(pad * 2);
    let cols = if (usable.saturating_sub(GAP)) / 2 >= 34 { 2usize } else { 1 };
    let card_w = (usable.saturating_sub(GAP * (cols as u16 - 1))) / cols as u16;
    if card_w < 14 {
        return;
    }
    let rows = group.items.len().div_ceil(cols);
    let head = if inner.height >= 8 { 4u16 } else { 0u16 };
    let grid_h = rows as u16 * (CARD_H + GAP);
    let total = head + grid_h;
    // 装得下就居中，装不下就顶格摆，省得内容跑出边框喵~
    let top = if total < inner.height {
        inner.y + (inner.height - total) / 2
    } else {
        inner.y
    };

    if head > 0 {
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::raw(" "),
                Span::styled("\u{f02d} ", Style::new().fg(tint)),
                Span::styled(group.sub, Style::new().fg(theme.subtext)),
            ]))
            .style(Style::new().bg(theme.base)),
            Rect::new(inner.x, top, inner.width, 1),
        );
        f.render_widget(
            Paragraph::new(Span::styled(
                format!(" {}", "─".repeat(inner.width.saturating_sub(2) as usize)),
                Style::new().fg(theme.surface0),
            ))
            .style(Style::new().bg(theme.base)),
            Rect::new(inner.x, top + 1, inner.width, 1),
        );
    }

    let grid_y = top + head;
    let scroll_rows = (help.scroll as usize / cols).min(rows.saturating_sub(1));
    for (slot, (key, desc)) in group.items.iter().enumerate().skip(scroll_rows * cols) {
        let col = slot % cols;
        let row = slot / cols - scroll_rows;
        let y = grid_y + row as u16 * (CARD_H + GAP);
        if y + CARD_H > inner.bottom() {
            break;
        }
        let x = inner.x + pad + col as u16 * (card_w + GAP);
        let card = Rect::new(x, y, card_w, CARD_H);
        f.render_widget(Block::new().style(Style::new().bg(theme.surface0)), card);
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(" ", Style::new()),
                Span::styled("\u{f0da} ", Style::new().fg(tint)),
                Span::styled(
                    *key,
                    Style::new().fg(theme.text).add_modifier(Modifier::BOLD),
                ),
            ]))
            .style(Style::new().bg(theme.surface0)),
            Rect::new(card.x, card.y, card.width, 1),
        );
        f.render_widget(
            Paragraph::new(Span::styled(
                format!("    {}", desc),
                Style::new().fg(theme.subtext),
            ))
            .style(Style::new().bg(theme.surface0)),
            Rect::new(card.x, card.y + 1, card.width, 1),
        );
    }
}

fn draw_search(
    f: &mut Frame,
    search: &SearchModal,
    icons: &fsx::IconRules,
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let width = 90u16.min(area.width.saturating_sub(4)).max(44);
    let height = 26u16.min(area.height.saturating_sub(2)).max(10);
    let rect = centered(area, width, height);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let title = format!("搜索 · {}", search.label);
    let foot = Line::from(" Tab 范围 · ↑↓ 选择 · Enter 跳转 · Esc 关闭 ")
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.overlay));
    let block = dialog_block(&title, theme, theme.accent).title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 8 || inner.width < 30 {
        return;
    }

    let field = Rect::new(inner.x + 1, inner.y + 1, inner.width.saturating_sub(2), 1);
    f.render_widget(Block::new().style(Style::new().bg(theme.surface0)), field);
    let before: String = search.chars[..search.cursor.min(search.chars.len())].iter().collect();
    let at = search.chars.get(search.cursor).copied();
    let after: String = search.chars[(search.cursor + usize::from(at.is_some())).min(search.chars.len())..]
        .iter()
        .collect();
    let mut spans = vec![
        Span::styled("  \u{f002}  ", Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled(before, Style::new().fg(theme.text)),
    ];
    match at {
        Some(ch) => spans.push(Span::styled(ch.to_string(), Style::new().bg(theme.accent).fg(theme.base))),
        None => {
            spans.push(Span::styled(" ", Style::new().bg(theme.accent).fg(theme.base)));
            if search.chars.is_empty() {
                spans.push(Span::styled(
                    "  输入名字，在当前目录里找一找喵~",
                    Style::new().fg(theme.overlay),
                ));
            }
        }
    }
    spans.push(Span::styled(after, Style::new().fg(theme.text)));
    f.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::new().bg(theme.surface0)),
        field,
    );

    let chip_y = field.bottom() + 2;
    if chip_y < inner.bottom() {
        let mut x = inner.x + 1;
        for (recursive, label) in [(false, " 当前目录 "), (true, " 递归 ")] {
            let chip_width = Line::from(label).width() as u16;
            if x + chip_width > inner.right().saturating_sub(12) {
                break;
            }
            let chip = Rect::new(x, chip_y, chip_width, 1);
            let active = search.recursive == recursive;
            f.render_widget(
                Paragraph::new(label)
                    .alignment(Alignment::Center)
                    .style(
                        Style::new()
                            .bg(if active { theme.accent } else { theme.surface0 })
                            .fg(if active { theme.base } else { theme.subtext })
                            .add_modifier(Modifier::BOLD),
                    ),
                chip,
            );
            hits.push((chip, Hit::SearchScope(recursive)));
            x += chip_width + 1;
        }
        if !search.chars.is_empty() {
            // 后台还在数的时候先打个招呼，别让人以为没结果喵~
            let count = if search.pending {
                format!("\u{f110} 搜索中… {}", search.results.len())
            } else if search.results.is_empty() {
                "没有结果".to_string()
            } else {
                format!("{} 个结果", search.results.len())
            };
            f.render_widget(
                Paragraph::new(Span::styled(format!("{count}  "), Style::new().fg(theme.overlay)))
                    .alignment(Alignment::Right)
                    .style(Style::new().bg(theme.base)),
                Rect::new(inner.x, chip_y, inner.width, 1),
            );
        }
    }

    let divider_y = chip_y + 2;
    let status_y = inner.bottom() - 1;
    let list_y = divider_y + 1;
    if divider_y < status_y {
        let line = "─".repeat(inner.width.saturating_sub(2) as usize);
        f.render_widget(
            Paragraph::new(Span::styled(line, Style::new().fg(theme.surface1)))
                .style(Style::new().bg(theme.base)),
            Rect::new(inner.x + 1, divider_y, inner.width.saturating_sub(2), 1),
        );
    }
    let list_height = status_y.saturating_sub(list_y) as usize;
    if list_height == 0 {
        return;
    }

    if search.results.is_empty() {
        let (icon, text) = if search.chars.is_empty() {
            ("\u{f002}", "输入关键字开始搜索喵~")
        } else {
            ("\u{f071}", "这里没有找到匹配的东西喵")
        };
        f.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(
                    format!("{icon}  {text}"),
                    Style::new().fg(if search.chars.is_empty() { theme.overlay } else { theme.yellow }),
                )),
            ])
            .alignment(Alignment::Center)
            .style(Style::new().bg(theme.base)),
            Rect::new(inner.x, list_y + (list_height / 3) as u16, inner.width, 1),
        );
    } else {
        let needle = search.chars.iter().collect::<String>();
        let mut offset = search.selected.saturating_sub(list_height.saturating_sub(1));
        offset = offset.min(search.results.len().saturating_sub(list_height));
        for (row, index) in (offset..search.results.len()).take(list_height).enumerate() {
            let path = &search.results[index];
            let rel = path.strip_prefix(&search.base).unwrap_or(path).to_string_lossy();
            let rel = fsx::clean(&rel);
            let is_dir = path.is_dir();
            let selected = index == search.selected;
            let bg = if selected { theme.surface0 } else { theme.base };
            let row_rect = Rect::new(inner.x, list_y + row as u16, inner.width, 1);
            f.render_widget(Block::new().style(Style::new().bg(bg)), row_rect);
            let marker = if selected { "▌ " } else { "  " };
            let custom = path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| icons.icon_for(name, is_dir));
            let (icon, color) = match custom {
                Some(icon) => (icon, if is_dir { theme.blue } else { theme.text }),
                None if is_dir => (fsx::glyph(fsx::Kind::Dir).to_string(), theme.blue),
                None if fsx::is_image(path) => (fsx::glyph(fsx::Kind::Image).to_string(), theme.accent2),
                None => (fsx::glyph(fsx::Kind::Text).to_string(), theme.subtext),
            };
            let mut spans = vec![
                Span::styled(marker, Style::new().fg(theme.accent)),
                Span::styled(format!("{icon}  "), Style::new().fg(color)),
            ];
            spans.extend(highlight(&rel, &needle, theme));
            f.render_widget(
                Paragraph::new(Line::from(spans)).style(Style::new().bg(bg)),
                row_rect,
            );
            hits.push((row_rect, Hit::SearchRow(index)));
        }
    }

    let scope = if search.recursive { "递归" } else { "当前目录" };
    let status = if search.chars.is_empty() {
        format!("  {scope} · 输入关键字开始找")
    } else if search.results.is_empty() {
        format!("  {scope} · 0 个结果")
    } else {
        let suffix = if search.truncated { " · 只显示前 500 个" } else { "" };
        format!("  {scope} · {} 个结果{suffix}", search.results.len())
    };
    f.render_widget(
        Paragraph::new(Span::styled(status, Style::new().fg(theme.overlay)))
            .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, status_y, inner.width, 1),
    );
}

fn highlight(text: &str, needle: &str, theme: Theme) -> Vec<Span<'static>> {
    let base = Style::new().fg(theme.text);
    let plain = vec![Span::styled(text.to_string(), base)];
    if needle.is_empty() {
        return plain;
    }
    let hay = text.to_lowercase();
    let needle = needle.to_lowercase();
    let mut spans = Vec::new();
    let mut start = 0usize;
    for (index, _) in hay.match_indices(&needle) {
        if index < start {
            continue;
        }
        let end = index + needle.len();
        let (Some(before), Some(hit)) = (text.get(start..index), text.get(index..end)) else {
            continue;
        };
        if !before.is_empty() {
            spans.push(Span::styled(before.to_string(), base));
        }
        spans.push(Span::styled(
            hit.to_string(),
            Style::new().fg(theme.accent2).add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        ));
        start = end;
    }
    match text.get(start..) {
        Some(rest) if !rest.is_empty() => spans.push(Span::styled(rest.to_string(), base)),
        _ => {}
    }
    if spans.is_empty() {
        plain
    } else {
        spans
    }
}

enum BookLine {
    Header(String),
    Entry(usize, usize),
}

fn draw_bookmarks(
    f: &mut Frame,
    bookmarks: &BookmarksModal,
    paths: &[Bookmark],
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let width = 76u16.min(area.width.saturating_sub(4)).max(44);
    let height = 24u16.min(area.height.saturating_sub(2)).max(10);
    let rect = centered(area, width, height);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let foot = Line::from(" ↑↓ · Enter 跳转 · Ctrl+t 分类 · Ctrl+d 删除 · Esc ")
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.overlay));
    let block = dialog_block("书签", theme, theme.accent2).title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 8 || inner.width < 30 {
        return;
    }

    let field = Rect::new(inner.x + 1, inner.y + 1, inner.width.saturating_sub(2), 1);
    f.render_widget(Block::new().style(Style::new().bg(theme.surface0)), field);
    let before: String = bookmarks.chars[..bookmarks.cursor.min(bookmarks.chars.len())].iter().collect();
    let at = bookmarks.chars.get(bookmarks.cursor).copied();
    let after: String = bookmarks.chars[(bookmarks.cursor + usize::from(at.is_some())).min(bookmarks.chars.len())..]
        .iter()
        .collect();
    let mut spans = vec![
        Span::styled("  \u{f02e}  ", Style::new().fg(theme.accent2).add_modifier(Modifier::BOLD)),
        Span::styled(before, Style::new().fg(theme.text)),
    ];
    match at {
        Some(ch) => spans.push(Span::styled(ch.to_string(), Style::new().bg(theme.accent).fg(theme.base))),
        None => {
            spans.push(Span::styled(" ", Style::new().bg(theme.accent).fg(theme.base)));
            if bookmarks.chars.is_empty() {
                spans.push(Span::styled("  搜索书签路径", Style::new().fg(theme.overlay)));
            }
        }
    }
    spans.push(Span::styled(after, Style::new().fg(theme.text)));
    f.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::new().bg(theme.surface0)),
        field,
    );

    let divider_y = field.bottom() + 2;
    let status_y = inner.bottom() - 1;
    let list_y = divider_y + 1;
    if divider_y < status_y {
        f.render_widget(
            Paragraph::new(Span::styled(
                "─".repeat(inner.width.saturating_sub(2) as usize),
                Style::new().fg(theme.surface1),
            ))
            .style(Style::new().bg(theme.base)),
            Rect::new(inner.x + 1, divider_y, inner.width.saturating_sub(2), 1),
        );
    }
    let list_height = status_y.saturating_sub(list_y) as usize;
    if list_height == 0 {
        return;
    }

    let query = bookmarks.chars.iter().collect::<String>();
    let matches = bookmark_filter(paths, &query);
    let selected = bookmarks.selected.min(matches.len().saturating_sub(1));

    if matches.is_empty() {
        let text = if paths.is_empty() {
            "还没有书签喵~ 在目录里按 B 收藏它"
        } else {
            "没有匹配的书签喵"
        };
        f.render_widget(
            Paragraph::new(Span::styled(format!("\u{f02e}  {text}"), Style::new().fg(theme.overlay)))
                .alignment(Alignment::Center)
                .style(Style::new().bg(theme.base)),
            Rect::new(inner.x, list_y + (list_height / 3) as u16, inner.width, 1),
        );
    } else {
        let mut display: Vec<BookLine> = Vec::new();
        let mut previous: Option<String> = None;
        for (position, full_index) in matches.iter().enumerate() {
            let bookmark = &paths[*full_index];
            if previous.as_deref() != Some(bookmark.category.as_str()) {
                display.push(BookLine::Header(bookmark.category.clone()));
                previous = Some(bookmark.category.clone());
            }
            display.push(BookLine::Entry(*full_index, position));
        }
        let selected_line = display
            .iter()
            .position(|line| matches!(line, BookLine::Entry(_, position) if *position == selected))
            .unwrap_or(0);
        let mut offset = selected_line.saturating_sub(list_height.saturating_sub(1));
        offset = offset.min(display.len().saturating_sub(list_height));
        for (row, line) in display.iter().skip(offset).take(list_height).enumerate() {
            let row_rect = Rect::new(inner.x, list_y + row as u16, inner.width, 1);
            match line {
                BookLine::Header(category) => {
                    f.render_widget(
                        Paragraph::new(Line::from(vec![
                            Span::raw("  "),
                            Span::styled("▸ ", Style::new().fg(theme.accent2)),
                            Span::styled(category.clone(), Style::new().fg(theme.accent2).add_modifier(Modifier::BOLD)),
                            Span::styled(
                                format!("  {}", matches.iter().filter(|index| paths[**index].category == *category).count()),
                                Style::new().fg(theme.overlay),
                            ),
                        ]))
                        .style(Style::new().bg(theme.mantle)),
                        row_rect,
                    );
                }
                BookLine::Entry(full_index, position) => {
                    let bookmark = &paths[*full_index];
                    let name = fsx::clean(&pretty_path(&bookmark.path));
                    let is_selected = *position == selected;
                    let bg = if is_selected { theme.surface0 } else { theme.base };
                    f.render_widget(Block::new().style(Style::new().bg(bg)), row_rect);
                    let marker = if is_selected { "▌ " } else { "  " };
                    let is_dir = bookmark.path.is_dir();
                    let (icon, color) = if is_dir {
                        (fsx::glyph(fsx::Kind::Dir), theme.blue)
                    } else if fsx::is_image(&bookmark.path) {
                        (fsx::glyph(fsx::Kind::Image), theme.accent2)
                    } else {
                        (fsx::glyph(fsx::Kind::Text), theme.subtext)
                    };
                    let mut spans = vec![
                        Span::styled(marker, Style::new().fg(theme.accent2)),
                        Span::styled(format!("{icon}  "), Style::new().fg(color)),
                    ];
                    spans.extend(highlight(&name, &query, theme));
                    f.render_widget(
                        Paragraph::new(Line::from(spans)).style(Style::new().bg(bg)),
                        row_rect,
                    );
                    hits.push((row_rect, Hit::Bookmark(*full_index)));
                }
            }
        }
    }

    let status = if paths.is_empty() {
        "  0 个书签".to_string()
    } else {
        let mut categories: Vec<&str> = Vec::new();
        for bookmark in paths {
            if !categories.contains(&bookmark.category.as_str()) {
                categories.push(&bookmark.category);
            }
        }
        if matches.len() == paths.len() {
            format!("  {} 个书签 · {} 个分类", paths.len(), categories.len())
        } else {
            format!("  {} / {} 个书签 · {} 个分类", matches.len(), paths.len(), categories.len())
        }
    };
    f.render_widget(
        Paragraph::new(Span::styled(status, Style::new().fg(theme.overlay)))
            .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, status_y, inner.width, 1),
    );
}
