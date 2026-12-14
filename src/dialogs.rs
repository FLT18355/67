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
    f.render_widget(Paragraph::new(lines).style(Style::new().bg(theme.surface0)), text_area);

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
    let (bg, fg) = if active { (accent, theme.base) } else { (theme.surface1, theme.subtext) };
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
    let rect = centered(area, 62, 12);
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
    let mut lines = vec![
        Line::from(Span::styled(
            "  另一边的窗格里已经有同名的小东西啦喵~",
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
            .style(Style::new().bg(theme.surface0)),
        Rect::new(inner.x, inner.y, inner.width, intro_height),
    );

    for (index, (label, key)) in CONFLICT_CHOICES.iter().enumerate() {
        let y = choices_top + index as u16;
        if y >= inner.bottom() {
            break;
        }
        let row = Rect::new(inner.x + 1, y, inner.width.saturating_sub(2), 1);
        let selected = index == conflict.cursor;
        let bg = if selected { theme.accent } else { theme.surface0 };
        let fg = if selected { theme.base } else { theme.text };
        f.render_widget(Block::new().style(Style::new().bg(bg)), row);
        f.render_widget(
            Paragraph::new(Span::styled(
                format!("  {label}"),
                Style::new().fg(fg).add_modifier(if selected { Modifier::BOLD } else { Modifier::empty() }),
            ))
            .style(Style::new().bg(bg)),
            Rect::new(row.x, row.y, row.width.saturating_sub(4), 1),
        );
        f.render_widget(
            Paragraph::new(*key)
                .alignment(Alignment::Right)
                .style(Style::new().fg(if selected { theme.base } else { theme.overlay }).bg(bg)),
            Rect::new(row.right().saturating_sub(4), row.y, 3, 1),
        );
        hits.push((row, Hit::Conflict(index)));
    }
}

pub fn draw_input(f: &mut Frame, input: &Input, area: Rect, theme: Theme) {
    let rect = centered(area, 64, 9);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let title = match &input.kind {
        InputKind::NewDir => "新建文件夹",
        InputKind::NewFile => "新建文件",
        InputKind::Rename(_) => "重命名",
    };
    let foot = Line::from(" Enter 确定 · Esc 取消 ")
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.overlay));
    let block = dialog_block(title, theme, theme.accent).title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 4 || inner.width < 10 {
        return;
    }

    f.render_widget(
        Paragraph::new(Span::styled(
            format!("  {}", input.label),
            Style::new().fg(theme.subtext),
        ))
        .style(Style::new().bg(theme.surface0)),
        Rect::new(inner.x, inner.y, inner.width, 1),
    );

    let field = Rect::new(inner.x + 1, inner.y + 2, inner.width.saturating_sub(2), 3);
    let field_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.surface2))
        .style(Style::new().bg(theme.base));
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
        Paragraph::new(Line::from(spans)).style(Style::new().bg(theme.base)),
        field_inner,
    );

    if let InputKind::Rename(src) = &input.kind {
        let old = pretty_path(src);
        if inner.height >= 6 {
            f.render_widget(
                Paragraph::new(Span::styled(format!("  原来：{old}"), Style::new().fg(theme.overlay)))
                    .style(Style::new().bg(theme.surface0)),
                Rect::new(inner.x, inner.y + 5, inner.width, 1),
            );
        }
    }
}
