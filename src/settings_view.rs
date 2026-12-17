// 全屏双栏设置喵~ 左边分类，右边改这一类的值
use crate::state::{
    BRAND, Hit, SETTINGS_CATEGORIES, SettingsData, SettingsFocus, SettingsModal, VERSION,
    editor_name,
};
use crate::theme::{self, Theme};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph, Wrap};

struct Category {
    name: &'static str,
    sub: &'static str,
    icon: &'static str,
}

const CATEGORIES: [Category; SETTINGS_CATEGORIES] = [
    Category { name: "外观", sub: "配色与列表", icon: "\u{f1fc}" },
    Category { name: "浏览", sub: "隐藏与排序", icon: "\u{f0ca}" },
    Category { name: "操作", sub: "文件与编辑器", icon: "\u{f085}" },
    Category { name: "关于", sub: "版本与信息", icon: "\u{f05a}" },
];

pub fn draw_settings(
    f: &mut Frame,
    area: Rect,
    settings: &SettingsData,
    modal: SettingsModal,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    f.render_widget(Block::new().style(Style::new().bg(theme.base).fg(theme.text)), area);
    let parts = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(8),
        Constraint::Length(1),
    ])
    .split(area);
    draw_top(f, parts[0], theme);
    draw_bottom(f, parts[2], theme);

    let outer = Rect::new(parts[1].x + 2, parts[1].y, parts[1].width.saturating_sub(4), parts[1].height);
    if outer.width < 40 || outer.height < 8 {
        return;
    }
    let card_height = outer.height.min(22);
    let main = Rect::new(
        outer.x,
        outer.y + (outer.height - card_height) / 2,
        outer.width,
        card_height,
    );
    let sidebar_width = 26u16.min(main.width / 3).max(18);
    let cols = Layout::horizontal([
        Constraint::Length(sidebar_width),
        Constraint::Length(1),
        Constraint::Min(20),
    ])
    .split(main);

    draw_sidebar(f, cols[0], settings, modal, theme, hits);
    draw_panel(f, cols[2], settings, modal, theme, hits);
}

fn draw_top(f: &mut Frame, area: Rect, theme: Theme) {
    f.render_widget(Block::new().style(Style::new().bg(theme.mantle)), area);
    let left = Line::from(vec![
        Span::styled(" \u{f005} ", Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled(BRAND, Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled("  设置中心", Style::new().fg(theme.text).add_modifier(Modifier::BOLD)),
        Span::styled(format!("   {VERSION}"), Style::new().fg(theme.overlay)),
    ]);
    f.render_widget(Paragraph::new(left).style(Style::new().bg(theme.mantle)), area);
    f.render_widget(
        Paragraph::new(Line::from(" Esc 保存并返回 ").alignment(Alignment::Right))
            .style(Style::new().fg(theme.subtext).bg(theme.mantle)),
        area,
    );
}

fn draw_bottom(f: &mut Frame, area: Rect, theme: Theme) {
    f.render_widget(Block::new().style(Style::new().bg(theme.mantle)), area);
    let hints = Line::from(vec![
        Span::styled(" ↑↓", Style::new().fg(theme.accent)),
        Span::styled(" 选择   ", Style::new().fg(theme.overlay)),
        Span::styled("Tab", Style::new().fg(theme.accent)),
        Span::styled(" 切换左右   ", Style::new().fg(theme.overlay)),
        Span::styled("←→", Style::new().fg(theme.accent)),
        Span::styled(" 调整   ", Style::new().fg(theme.overlay)),
        Span::styled("Enter", Style::new().fg(theme.accent)),
        Span::styled(" 确认   ", Style::new().fg(theme.overlay)),
        Span::styled("Esc", Style::new().fg(theme.accent)),
        Span::styled(" 保存 ", Style::new().fg(theme.overlay)),
    ]);
    f.render_widget(Paragraph::new(hints).style(Style::new().bg(theme.mantle)), area);
    f.render_widget(
        Paragraph::new(Line::from(" 67 · 双窗格文件管理器 ").alignment(Alignment::Right))
            .style(Style::new().fg(theme.overlay).bg(theme.mantle)),
        area,
    );
}

fn draw_sidebar(
    f: &mut Frame,
    area: Rect,
    settings: &SettingsData,
    modal: SettingsModal,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let border = if modal.focus == SettingsFocus::Categories { theme.surface2 } else { theme.surface1 };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border))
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

    let row_h = 2u16;
    for (index, category) in CATEGORIES.iter().enumerate() {
        let y = inner.y + index as u16 * row_h;
        if y + row_h > inner.bottom() {
            break;
        }
        let rect = Rect::new(inner.x, y, inner.width, row_h);
        let selected = index == modal.category;
        let bg = if selected { theme.surface0 } else { theme.mantle };
        f.render_widget(Block::new().style(Style::new().bg(bg)), rect);
        let bar = if selected { "▌" } else { " " };
        let name_style = if selected {
            Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(theme.text)
        };
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(format!(" {bar}"), Style::new().fg(theme.accent)),
                Span::styled(format!("{}  ", category.icon), Style::new().fg(if selected { theme.accent2 } else { theme.overlay })),
                Span::styled(category.name, name_style),
            ]))
            .style(Style::new().bg(bg)),
            Rect::new(rect.x, rect.y, rect.width, 1),
        );
        f.render_widget(
            Paragraph::new(Span::styled(
                format!("    {}", category.sub),
                Style::new().fg(if selected { theme.subtext } else { theme.overlay }),
            ))
            .style(Style::new().bg(bg)),
            Rect::new(rect.x, rect.y + 1, rect.width, 1),
        );
        hits.push((rect, Hit::SettingsCategory(index)));
    }

    if inner.height >= 11 {
        let info_y = inner.bottom() - 2;
        f.render_widget(
            Paragraph::new(Span::styled(
                format!("  {} 个主题可选", theme::THEMES.len()),
                Style::new().fg(theme.overlay),
            )),
            Rect::new(inner.x, info_y, inner.width, 1),
        );
        f.render_widget(
            Paragraph::new(Span::styled(
                format!("  当前：{}", theme::theme(settings.theme).name),
                Style::new().fg(theme.accent2),
            )),
            Rect::new(inner.x, info_y + 1, inner.width, 1),
        );
    }
}

fn draw_panel(
    f: &mut Frame,
    area: Rect,
    settings: &SettingsData,
    modal: SettingsModal,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let category = &CATEGORIES[modal.category];
    let border = if modal.focus == SettingsFocus::Options { theme.surface2 } else { theme.surface1 };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border))
        .style(Style::new().bg(theme.mantle))
        .title_top(Line::from(vec![
            Span::raw(" "),
            Span::styled(format!("{} ", category.icon), Style::new().fg(theme.accent2)),
            Span::styled(category.name, Style::new().fg(theme.text).add_modifier(Modifier::BOLD)),
            Span::raw(" "),
        ]));
    let inner = block.inner(area);
    f.render_widget(block, area);
    if inner.height < 4 || inner.width < 20 {
        return;
    }

    let header = Rect::new(inner.x + 2, inner.y, inner.width.saturating_sub(4), 3.min(inner.height));
    let mut title = vec![
        Line::from(Span::styled(
            category.sub,
            Style::new().fg(theme.subtext).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            match modal.category {
                0 => "配色、列表信息和看图协议都住在这里",
                1 => "决定列表里先看到谁、藏起谁",
                2 => "控制危险操作和被叫出来的编辑器",
                _ => "67 的版本信息与使用小提示",
            },
            Style::new().fg(theme.overlay),
        )),
    ];
    if modal.category == 0 {
        title.push(swatches(theme));
    }
    f.render_widget(
        Paragraph::new(title)
            .style(Style::new().bg(theme.mantle))
            .wrap(Wrap { trim: true }),
        header,
    );

    if modal.category == 3 {
        draw_about(f, inner, theme);
        return;
    }

    if inner.height >= 16 {
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("  ✦ ", Style::new().fg(theme.accent2)),
                Span::styled("改动会自动保存到 ", Style::new().fg(theme.overlay)),
                Span::styled("~/.config/67/config.toml", Style::new().fg(theme.subtext)),
            ])),
            Rect::new(inner.x, inner.bottom().saturating_sub(2), inner.width, 1),
        );
    }
    let options = option_defs(modal.category);
    let mut y = inner.y + 4;
    for (index, (icon, label, desc)) in options.iter().enumerate() {
        let height = 3u16;
        if y + height > inner.bottom() {
            break;
        }
        let rect = Rect::new(inner.x, y, inner.width, height);
        let selected = modal.focus == SettingsFocus::Options && modal.option == index;
        let bg = if selected { theme.surface0 } else { theme.mantle };
        f.render_widget(Block::new().style(Style::new().bg(bg)), rect);
        if selected {
            f.render_widget(
                Paragraph::new(Span::styled("▌", Style::new().fg(theme.accent))).style(Style::new().bg(bg)),
                Rect::new(rect.x, rect.y, 1, height),
            );
        }
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(format!("  {icon} "), Style::new().fg(theme.accent2)),
                Span::styled(*label, Style::new().fg(theme.text).add_modifier(Modifier::BOLD)),
            ]))
            .style(Style::new().bg(bg)),
            Rect::new(rect.x, rect.y, rect.width.saturating_sub(16), 1),
        );
        f.render_widget(
            Paragraph::new(value_text(modal.category, index, settings, theme))
                .alignment(Alignment::Right)
                .style(Style::new().bg(bg)),
            Rect::new(rect.right().saturating_sub(18), rect.y, 16, 1),
        );
        f.render_widget(
            Paragraph::new(Span::styled(format!("    {desc}"), Style::new().fg(theme.overlay)))
                .style(Style::new().bg(bg)),
            Rect::new(rect.x, rect.y + 1, rect.width, 1),
        );
        hits.push((rect, Hit::SettingsRow(index)));
        y += height;
    }

    if modal.category == 0 && y + 7 <= inner.bottom().saturating_sub(2) {
        draw_preview(f, Rect::new(inner.x + 1, y + 1, inner.width.saturating_sub(2), 6), theme);
    }
}

fn draw_preview(f: &mut Frame, area: Rect, theme: Theme) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.surface2))
        .style(Style::new().bg(theme.base))
        .title_top(Line::from(vec![
            Span::raw(" "),
            Span::styled("✦ 预览 · 当前主题 × 列表", Style::new().fg(theme.accent2)),
            Span::raw(" "),
        ]));
    let inner = block.inner(area);
    f.render_widget(block, area);
    if inner.height < 3 {
        return;
    }
    let rows = [
        ("\u{f07b}", "projects", "—", "刚刚", theme.blue, true),
        ("\u{f15b}", "note.md", "2K", "1h", theme.subtext, false),
        ("\u{f1c5}", "photo.png", "1.2M", "3d", theme.accent2, false),
    ];
    for (index, (icon, name, size, age, color, is_dir)) in rows.iter().enumerate() {
        if index as u16 >= inner.height {
            break;
        }
        let rect = Rect::new(inner.x, inner.y + index as u16, inner.width, 1);
        let bg = if index == 0 { theme.surface0 } else { theme.base };
        f.render_widget(Block::new().style(Style::new().bg(bg)), rect);
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(if index == 0 { "▌ " } else { "  " }, Style::new().fg(theme.accent)),
                Span::styled(format!("{icon} "), Style::new().fg(*color)),
                Span::styled(
                    *name,
                    if *is_dir {
                        Style::new().fg(theme.text).add_modifier(Modifier::BOLD)
                    } else {
                        Style::new().fg(theme.text)
                    },
                ),
            ]))
            .style(Style::new().bg(bg)),
            Rect::new(rect.x, rect.y, rect.width.saturating_sub(12), 1),
        );
        f.render_widget(
            Paragraph::new(Span::styled(format!("{size}  {age}"), Style::new().fg(theme.overlay)))
                .alignment(Alignment::Right)
                .style(Style::new().bg(bg)),
            Rect::new(rect.x, rect.y, rect.width, 1),
        );
    }
}

fn option_defs(category: usize) -> Vec<(&'static str, &'static str, &'static str)> {
    match category {
        0 => vec![
            ("\u{f1fc}", "配色主题", "Catppuccin 家族与紫糖，左右切换立刻生效"),
            ("\u{f0ce}", "显示大小与时间", "列表里显示体积和修改时间两列"),
            ("\u{f03e}", "看图协议", "全屏看图用 Kitty 图形或 Chafa 字符渲染"),
            ("\u{f141}", "Starship 顶栏", "用本机 starship 的输出替换顶部标题（需要已安装）"),
            ("\u{f1d3}", "Git 状态标记", "窗格标题的分支和列表里的改动标记（顶栏已有就不用开）"),
        ],
        1 => vec![
            ("\u{f06e}", "显示隐藏文件", "把以 . 开头的小秘密也放出来"),
            ("\u{f0dc}", "排序方式", "窗格里的排队规则"),
            ("\u{f07b}", "文件夹优先", "文件夹永远排在文件前面"),
        ],
        2 => vec![
            ("\u{f071}", "删除前确认", "给手滑加一层小猫垫"),
            ("\u{f044}", "默认编辑器", "来自 $VISUAL / $EDITOR，用来打开文件"),
        ],
        _ => Vec::new(),
    }
}

fn value_text(category: usize, index: usize, settings: &SettingsData, theme: Theme) -> Span<'static> {
    let (text, color) = match (category, index) {
        (0, 0) => (format!("{}  ›", theme::theme(settings.theme).name), theme.accent2),
        (0, 1) => toggle_span(settings.show_meta, theme),
        (0, 2) => (settings.graphics.label().to_string(), theme.peach),
        (0, 3) => toggle_span(settings.starship, theme),
        (0, 4) => toggle_span(settings.git_status, theme),
        (1, 0) => toggle_span(settings.show_hidden, theme),
        (1, 1) => (settings.sort.label().to_string(), theme.blue),
        (1, 2) => toggle_span(settings.dirs_first, theme),
        (2, 0) => toggle_span(settings.confirm_delete, theme),
        (2, 1) => (editor_name(), theme.teal),
        _ => ("—".into(), theme.overlay),
    };
    Span::styled(format!("{text}  "), Style::new().fg(color).add_modifier(Modifier::BOLD))
}

fn toggle_span(on: bool, theme: Theme) -> (String, ratatui::style::Color) {
    if on {
        ("● 开启".into(), theme.green)
    } else {
        ("○ 关闭".into(), theme.overlay)
    }
}

fn swatches(theme: Theme) -> Line<'static> {
    let mut spans = vec![Span::raw("  ")];
    for color in [
        theme.accent,
        theme.accent2,
        theme.blue,
        theme.teal,
        theme.green,
        theme.yellow,
        theme.peach,
        theme.red,
    ] {
        spans.push(Span::styled("███", Style::new().fg(color)));
    }
    spans.push(Span::styled("   ✦ 调色盘", Style::new().fg(theme.overlay)));
    Line::from(spans)
}

fn draw_about(f: &mut Frame, inner: Rect, theme: Theme) {
    let rows = [
        ("版本", VERSION.to_string()),
        ("界面", "ratatui · Nerd Font · 双窗格".to_string()),
        ("菜单", "居中网格，↑↓←→ 四向选择".to_string()),
        ("配置", "~/.config/67/config.toml".to_string()),
        ("解压", "tar · zip · 7z · rar · gz · xz · bz2 · zst".to_string()),
    ];
    let mut y = inner.y + 4;
    for (label, value) in rows {
        if y + 1 >= inner.bottom() {
            break;
        }
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(format!("  {label:<6}"), Style::new().fg(theme.overlay)),
                Span::styled(value, Style::new().fg(theme.text)),
            ])),
            Rect::new(inner.x + 1, y, inner.width.saturating_sub(2), 1),
        );
        y += 2;
    }
    if y + 1 < inner.bottom() {
        f.render_widget(
            Paragraph::new(Span::styled(
                "  按 Tab 在分类和选项之间切换，Esc 保存并返回喵~",
                Style::new().fg(theme.accent2),
            )),
            Rect::new(inner.x + 1, inner.bottom() - 2, inner.width.saturating_sub(2), 1),
        );
    }
}
