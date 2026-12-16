// 会挡住路的三个小对话框喵~ 删除确认、重名冲突、名字输入
use crate::fsx;
use crate::state::*;
use crate::theme::Theme;
use crate::ui::{centered, dialog_block, pretty_path, shadow};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

pub fn draw_confirm(
    f: &mut Frame,
    confirm: &Confirm,
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let rect = centered(area, 58, 10);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let foot = Line::from(" Enter 确认 · Esc 取消 ")
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.overlay));
    let block = dialog_block("确认删除", theme, theme.red).title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 3 || inner.width < 10 {
        return;
    }

    let text_bottom = inner.bottom().saturating_sub(2);
    let text_area = Rect::new(inner.x, inner.y, inner.width, text_bottom.saturating_sub(inner.y));
    let mut lines = vec![
        Line::from(Span::styled(
            format!("  要永久删掉这 {} 个小东西吗喵？", confirm.paths.len()),
            Style::new().fg(theme.text).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];
    for path in confirm.paths.iter().take(2) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        lines.push(Line::from(vec![
            Span::styled("  \u{f1f8} ", Style::new().fg(theme.red)),
            Span::styled(name.into_owned(), Style::new().fg(theme.subtext)),
        ]));
    }
    if confirm.paths.len() > 2 {
        lines.push(Line::from(Span::styled(
            format!("  …还有 {} 个", confirm.paths.len() - 2),
            Style::new().fg(theme.overlay),
        )));
    }
    f.render_widget(Paragraph::new(lines).style(Style::new().bg(theme.base)), text_area);

    let no = "  取消 (n)  ";
    let yes = "  删除 (y)  ";
    let buttons = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(no.len() as u16 + 2),
        Constraint::Length(2),
        Constraint::Length(yes.len() as u16 + 2),
        Constraint::Fill(1),
    ])
    .split(Rect::new(inner.x, inner.bottom() - 1, inner.width, 1));
    draw_choice(f, buttons[1], no, !confirm.yes, theme.accent, theme, hits, Hit::Confirm(false));
    draw_choice(f, buttons[3], yes, confirm.yes, theme.red, theme, hits, Hit::Confirm(true));
}

fn draw_choice(
    f: &mut Frame,
    area: Rect,
    label: &str,
    active: bool,
    accent: ratatui::style::Color,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
    hit: Hit,
) {
    let (bg, fg) = if active { (accent, theme.base) } else { (theme.surface0, theme.subtext) };
    f.render_widget(
        Paragraph::new(label)
            .alignment(Alignment::Center)
            .style(Style::new().bg(bg).fg(fg).add_modifier(Modifier::BOLD)),
        area,
    );
    hits.push((area, hit));
}

pub fn draw_conflict(
    f: &mut Frame,
    conflict: &Conflict,
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let rect = centered(area, 64, 14);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let block = dialog_block("同名冲突", theme, theme.red);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 8 || inner.width < 20 {
        return;
    }

    let names: Vec<String> = conflict
        .sources
        .iter()
        .filter(|src| src.file_name().is_some_and(|name| fsx::lexists(&conflict.dest.join(name))))
        .map(|src| src.file_name().unwrap_or_default().to_string_lossy().into_owned())
        .collect();
    let dest = pretty_path(&conflict.dest);
    let verb = match conflict.op {
        TransferOp::Copy => "复制",
        TransferOp::Move => "移动",
    };
    let mut lines = vec![
        Line::from(Span::styled(
            format!("  {verb}时遇到 {} 个同名的小东西喵~", names.len()),
            Style::new().fg(theme.text).add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled("  目标：", Style::new().fg(theme.overlay)),
            Span::styled(dest, Style::new().fg(theme.subtext)),
        ]),
        Line::from(""),
    ];
    for name in names.iter().take(2) {
        lines.push(Line::from(vec![
            Span::styled("  \u{f071} ", Style::new().fg(theme.yellow)),
            Span::styled(name.clone(), Style::new().fg(theme.subtext)),
        ]));
    }
    if names.len() > 2 {
        lines.push(Line::from(Span::styled(
            format!("  …还有 {} 个同名项", names.len() - 2),
            Style::new().fg(theme.overlay),
        )));
    }
    let choices_top = inner.bottom().saturating_sub(CONFLICT_CHOICES.len() as u16);
    let intro_height = choices_top.saturating_sub(inner.y).min(lines.len() as u16);
    f.render_widget(
        Paragraph::new(lines.into_iter().take(intro_height as usize).collect::<Vec<_>>())
            .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, inner.y, inner.width, intro_height),
    );

    for (index, (label, key)) in CONFLICT_CHOICES.iter().enumerate() {
        let y = choices_top + index as u16;
        if y >= inner.bottom() {
            break;
        }
        let row = Rect::new(inner.x + 1, y, inner.width.saturating_sub(2), 1);
        let selected = index == conflict.cursor;
        let bg = if selected { theme.surface0 } else { theme.base };
        let fg = if selected { theme.accent } else { theme.text };
        f.render_widget(Block::new().style(Style::new().bg(bg)), row);
        f.render_widget(
            Paragraph::new(Span::styled(
                if selected { format!("▌ {label}") } else { format!("  {label}") },
                Style::new().fg(fg).add_modifier(if selected { Modifier::BOLD } else { Modifier::empty() }),
            ))
            .style(Style::new().bg(bg)),
            Rect::new(row.x, row.y, row.width.saturating_sub(4), 1),
        );
        f.render_widget(
            Paragraph::new(*key)
                .alignment(Alignment::Right)
                .style(Style::new().fg(if selected { theme.accent2 } else { theme.overlay }).bg(bg)),
            Rect::new(row.right().saturating_sub(4), row.y, 3, 1),
        );
        hits.push((row, Hit::Conflict(index)));
    }
}

pub fn draw_input(
    f: &mut Frame,
    input: &Input,
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let create = matches!(input.kind, InputKind::Create { .. });
    let rect = centered(area, 70, if create { 14 } else { 11 });
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let title = match &input.kind {
        InputKind::Create { .. } => "新建项目",
        InputKind::Rename(_) => "重命名",
        InputKind::TransferRename { .. } => "改名后再放",
        InputKind::BookmarkCategory { .. } => "书签分类",
    };
    let foot = Line::from(if create {
        " Tab 切换类型 · Enter 创建 · Esc 取消 "
    } else {
        " Enter 确定 · Esc 取消 "
    })
    .alignment(Alignment::Right)
    .style(Style::new().fg(theme.overlay));
    let block = dialog_block(title, theme, theme.accent).title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 4 || inner.width < 16 {
        return;
    }

    let mut y = inner.y;
    if let InputKind::Create { dir } = input.kind {
        let mut x = inner.x + 1;
        for (label, mode_dir) in [("文件 ", false), ("文件夹 ", true)] {
            let selected = dir == mode_dir;
            let text = if selected { format!("▌ {label}") } else { format!(" {label}") };
            let width = Line::from(text.clone()).width() as u16;
            let chip = Rect::new(x, y, width, 1);
            f.render_widget(
                Paragraph::new(text).style(
                    Style::new()
                        .bg(if selected { theme.accent } else { theme.surface0 })
                        .fg(if selected { theme.base } else { theme.subtext })
                        .add_modifier(Modifier::BOLD),
                ),
                chip,
            );
            hits.push((chip, Hit::CreateMode(mode_dir)));
            x += width + 1;
        }
        f.render_widget(
            Paragraph::new(Span::styled(
                format!("  一次可以写多个名字，用逗号隔开 · 将创建{}", if dir { "文件夹" } else { "文件" }),
                Style::new().fg(theme.overlay),
            ))
            .style(Style::new().bg(theme.base)),
            Rect::new(x.saturating_sub(1), y, inner.right().saturating_sub(x), 1),
        );
        y += 2;
    }

    f.render_widget(
        Paragraph::new(Span::styled(
            format!("  {}", input.label),
            Style::new().fg(theme.subtext),
        ))
        .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, y, inner.width, 1),
    );
    y += 2;

    let field = Rect::new(inner.x + 1, y, inner.width.saturating_sub(2), 3);
    let field_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.surface2))
        .style(Style::new().bg(theme.mantle));
    let field_inner = field_block.inner(field);
    f.render_widget(field_block, field);
    let before: String = input.chars[..input.cursor.min(input.chars.len())].iter().collect();
    let at = input.chars.get(input.cursor).copied();
    let after: String = input.chars[(input.cursor + usize::from(at.is_some())).min(input.chars.len())..]
        .iter()
        .collect();
    let text_style = Style::new().fg(theme.text);
    let cursor_style = Style::new().bg(theme.accent).fg(theme.base);
    let mut spans = vec![Span::raw(" "), Span::styled(before, text_style)];
    match at {
        Some(ch) => spans.push(Span::styled(ch.to_string(), cursor_style)),
        None => spans.push(Span::styled(" ", cursor_style)),
    }
    spans.push(Span::styled(after, text_style));
    f.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::new().bg(theme.mantle)),
        field_inner,
    );
    y += 4;

    match &input.kind {
        InputKind::Create { dir } => {
            let names: Vec<String> = input
                .value()
                .split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_string)
                .collect();
            let kind = if *dir { "文件夹" } else { "文件" };
            if y < inner.bottom() {
                let preview = if names.is_empty() {
                    "  还没有名字喵~".to_string()
                } else if names.len() <= 3 {
                    format!("  将创建 {} 个{kind}：{}", names.len(), names.join(" · "))
                } else {
                    format!("  将创建 {} 个{kind}：{} · {} · …", names.len(), names[0], names[1])
                };
                f.render_widget(
                    Paragraph::new(Span::styled(preview, Style::new().fg(theme.accent2)))
                        .style(Style::new().bg(theme.base)),
                    Rect::new(inner.x, y, inner.width, 1),
                );
            }
        }
        InputKind::BookmarkCategory { .. } => {
            if inner.height >= 6 {
                f.render_widget(
                    Paragraph::new(Span::styled(
                        "  留空会归到默认分类，写个新名字就是新分类喵~",
                        Style::new().fg(theme.overlay),
                    ))
                    .style(Style::new().bg(theme.base)),
                    Rect::new(inner.x, inner.bottom() - 2, inner.width, 1),
                );
            }
        }
        InputKind::Rename(src) => {
            let old = pretty_path(src);
            if inner.height >= 6 {
                f.render_widget(
                    Paragraph::new(Span::styled(format!("  原来：{old}"), Style::new().fg(theme.overlay)))
                        .style(Style::new().bg(theme.base)),
                    Rect::new(inner.x, inner.bottom() - 2, inner.width, 1),
                );
            }
        }
        InputKind::TransferRename { src, .. } => {
            let old = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if inner.height >= 6 {
                f.render_widget(
                    Paragraph::new(Span::styled(
                        format!("  撞名的：{old} · 其余同名项会自动加 (1) 喵~"),
                        Style::new().fg(theme.overlay),
                    ))
                    .style(Style::new().bg(theme.base)),
                    Rect::new(inner.x, inner.bottom() - 2, inner.width, 1),
                );
            }
        }
    }

    let confirm_text = if create { " 创建 (Enter) " } else { " 确认 (Enter) " };
    let cancel_text = " 取消 (Esc) ";
    let confirm_width = Line::from(confirm_text).width() as u16;
    let cancel_width = Line::from(cancel_text).width() as u16;
    let row = inner.bottom() - 1;
    if inner.width >= confirm_width + cancel_width + 2 {
        let cancel = Rect::new(inner.right().saturating_sub(cancel_width), row, cancel_width, 1);
        let confirm = Rect::new(cancel.x.saturating_sub(confirm_width + 1), row, confirm_width, 1);
        f.render_widget(
            Paragraph::new(confirm_text)
                .alignment(Alignment::Center)
                .style(Style::new().bg(theme.accent).fg(theme.base).add_modifier(Modifier::BOLD)),
            confirm,
        );
        f.render_widget(
            Paragraph::new(cancel_text)
                .alignment(Alignment::Center)
                .style(Style::new().bg(theme.surface0).fg(theme.subtext)),
            cancel,
        );
        hits.push((confirm, Hit::InputSubmit));
        hits.push((cancel, Hit::InputCancel));
    }
}
