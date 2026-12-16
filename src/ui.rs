// 双窗格主界面喵~ 顶部极光、中央双栏、所有小爪子都画在这里
use crate::fsx::{self, Kind};
use crate::overlays;
use crate::state::*;
use crate::theme::Theme;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Cell, Paragraph, Row, Table, Wrap};
use std::path::{Path, PathBuf};

pub fn draw(f: &mut Frame, app: &mut App) {
    let theme = app.theme();
    let area = f.area();
    app.hits.clear();
    f.render_widget(Block::new().style(Style::new().bg(theme.base).fg(theme.text)), area);

    if let Modal::Settings(modal) = &app.modal {
        overlays::draw_settings(f, area, &app.settings, *modal, theme, &mut app.hits);
        return;
    }

    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(4),
        Constraint::Length(1),
    ])
    .split(area);
    draw_header(f, rows[0], theme, app);
    let interactive = matches!(app.modal, Modal::None);
    let cols = Layout::horizontal([
        Constraint::Percentage(50),
        Constraint::Length(1),
        Constraint::Percentage(50),
    ])
    .split(rows[1]);
    app.pane_areas = [cols[0], cols[2]];
    draw_pane(f, &mut app.panes[0], 0, app.active == 0, theme, cols[0], interactive, app.settings.show_meta, &mut app.hits);
    draw_gap(f, cols[1], theme);
    draw_pane(f, &mut app.panes[1], 1, app.active == 1, theme, cols[2], interactive, app.settings.show_meta, &mut app.hits);
    draw_footer(f, rows[2], theme, app.message.as_ref(), app.converting, interactive, &mut app.hits);
    overlays::draw_modal(f, app, area, theme);
}

fn draw_header(f: &mut Frame, area: Rect, theme: Theme, app: &App) {
    f.render_widget(Block::new().style(Style::new().bg(theme.mantle)), area);
    let left = Line::from(vec![
        Span::raw(" "),
        Span::styled("\u{f005} ", Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled(BRAND, Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled("   双窗格文件管理器", Style::new().fg(theme.subtext)),
    ]);
    f.render_widget(Paragraph::new(left).style(Style::new().bg(theme.mantle)), area);
    let side = if app.active == 0 { "左窗格" } else { "右窗格" };
    let right = Line::from(vec![
        Span::styled(format!(" {side} "), Style::new().fg(theme.base).bg(theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled(format!("  {}  ", theme.name), Style::new().fg(theme.accent2)),
        Span::styled(format!("{VERSION} "), Style::new().fg(theme.overlay)),
    ])
    .alignment(Alignment::Right);
    f.render_widget(Paragraph::new(right).style(Style::new().bg(theme.mantle)), area);
}

#[allow(clippy::too_many_arguments)]
fn draw_pane(
    f: &mut Frame,
    pane: &mut Pane,
    index: usize,
    active: bool,
    theme: Theme,
    area: Rect,
    interactive: bool,
    show_meta: bool,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let border = if active { theme.accent } else { theme.surface1 };
    let path = pane.display_path();
    let git = pane.git.as_ref().map(|git| {
        let color = if git.dirty() { theme.peach } else { theme.green };
        (git.badge(), color)
    });
    let git_width = git
        .as_ref()
        .map(|(text, _)| Line::from(text.as_str()).width() as u16 + 2)
        .unwrap_or(0);
    let max_path = area.width.saturating_sub(6 + git_width);
    let mut title_spans = vec![
        Span::raw(" "),
        Span::styled(
            if active { "\u{f0da} " } else { "\u{f0c8} " },
            Style::new().fg(if active { theme.accent } else { theme.overlay }),
        ),
        Span::styled(
            fit_path(&path, max_path),
            Style::new().fg(if active { theme.text } else { theme.subtext }).add_modifier(Modifier::BOLD),
        ),
    ];
    if let Some((text, color)) = git {
        title_spans.push(Span::styled(format!("  {text} "), Style::new().fg(color)));
    } else {
        title_spans.push(Span::raw(" "));
    }
    let title = Line::from(title_spans);
    let foot = Line::from(vec![
        Span::styled(format!(" {} 项 ", pane.entries.len()), Style::new().fg(theme.overlay)),
        Span::styled("· ", Style::new().fg(theme.surface2)),
        Span::styled(
            format!("{} 选中 ", pane.selected.len()),
            Style::new().fg(if pane.selected.is_empty() { theme.overlay } else { theme.accent }),
        ),
    ])
    .alignment(Alignment::Right);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border))
        .style(Style::new().bg(theme.base))
        .title_top(title)
        .title_bottom(foot);
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width < 3 || inner.height < 2 {
        return;
    }
    let parent_area = Rect::new(inner.x, inner.y, inner.width, 1);
    let list = Rect::new(inner.x, inner.y + 1, inner.width, inner.height - 1);
    let width = list.width;
    let show_age = show_meta && width >= 42;
    let show_size = show_meta && width >= 28;
    let has_git = pane.git.is_some();
    let mut constraints = if show_age {
        vec![Constraint::Length(2), Constraint::Min(6), Constraint::Length(6), Constraint::Length(5)]
    } else if show_size {
        vec![Constraint::Length(2), Constraint::Min(6), Constraint::Length(6)]
    } else {
        vec![Constraint::Length(2), Constraint::Min(4)]
    };
    if has_git {
        constraints.push(Constraint::Length(2));
    }
    let parent_cells = |theme: Theme| {
        let mut cells = vec![
            Cell::from(Span::styled(" ", Style::new())),
            Cell::from(Line::from(vec![
                Span::raw("  "),
                Span::styled("\u{f062} ", Style::new().fg(theme.accent2)),
                Span::styled("上级目录", Style::new().fg(theme.text)),
            ])),
        ];
        if show_size {
            cells.push(Cell::from(Line::from(Span::styled("—", Style::new().fg(theme.overlay))).right_aligned()));
        }
        if show_age {
            cells.push(Cell::from(Line::from(Span::styled("—", Style::new().fg(theme.overlay))).right_aligned()));
        }
        if has_git {
            cells.push(Cell::from("  "));
        }
        Row::new(cells)
    };

    f.render_widget(
        Table::new(vec![parent_cells(theme)], constraints.clone())
            .style(Style::new().bg(theme.base))
            .column_spacing(1),
        parent_area,
    );
    if interactive {
        hits.push((parent_area, Hit::Parent(index)));
    }

    if pane.entries.is_empty() {
        pane.offset = 0;
        if interactive && list.height > 0 {
            let (glyph, color) = if pane.error.is_some() { ("\u{f071}", theme.red) } else { ("\u{f07b}", theme.overlay) };
            let body = pane.error.clone().unwrap_or_else(|| "这里空空的喵~".into());
            let mid = Layout::vertical([Constraint::Fill(1), Constraint::Length(2), Constraint::Fill(1)])
                .split(list)[1];
            f.render_widget(
                Paragraph::new(vec![
                    Line::from(Span::styled(format!("{glyph}  {body}"), Style::new().fg(color))),
                    Line::from(Span::styled("按 n 放一个新东西进来吧", Style::new().fg(theme.overlay))),
                ])
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true })
                .style(Style::new().bg(theme.base)),
                mid,
            );
        }
        return;
    }

    let len = pane.entries.len();
    let cursor_row = pane.cursor.min(len - 1);
    let view_height = list.height as usize;
    let offset = visible_offset(cursor_row, pane.offset, len, view_height);
    pane.offset = offset;
    let end = (offset + view_height).min(len);
    let Pane { entries, selected, .. } = pane;
    for entry in &mut entries[offset..end] {
        entry.load_meta();
    }
    let mut rows = Vec::with_capacity(end.saturating_sub(offset));
    for row_index in offset..end {
        let entry = &entries[row_index];
        let marked = selected.contains(&entry.path);
        let selected_row = row_index == cursor_row;
        let bar = if selected_row { "\u{258c}" } else { " " };
        let mut name = vec![
            Span::styled(if marked { "\u{f111} " } else { "  " }, Style::new().fg(theme.accent)),
            Span::styled(
                entry.icon.as_deref().unwrap_or(fsx::glyph(entry.kind)),
                Style::new().fg(file_color(entry.kind, theme)),
            ),
            Span::raw(" "),
        ];
        name.push(Span::styled(
            entry.name.as_str(),
            if entry.is_dir {
                Style::new()
                    .fg(if marked {
                        theme.accent
                    } else if entry.dot {
                        theme.accent2
                    } else {
                        theme.text
                    })
                    .add_modifier(Modifier::BOLD)
            } else if marked {
                Style::new().fg(theme.accent)
            } else if entry.dot {
                // 点文件披上小紫粉的斗篷，一眼就认出来喵~
                Style::new().fg(theme.accent2)
            } else {
                Style::new().fg(theme.text)
            },
        ));
        if entry.is_symlink {
            name.push(Span::styled(" →", Style::new().fg(theme.overlay)));
        }
        let mut cells = vec![
            Cell::from(Span::styled(bar, Style::new().fg(theme.accent))),
            Cell::from(Line::from(name)),
        ];
        if show_size {
            let size = if entry.is_dir { "—".to_string() } else { fsx::human_size(entry.size) };
            cells.push(Cell::from(Line::from(Span::styled(size, Style::new().fg(theme.subtext))).right_aligned()));
        }
        if show_age {
            cells.push(Cell::from(Line::from(Span::styled(fsx::age(entry.modified), Style::new().fg(theme.overlay))).right_aligned()));
        }
        if has_git {
            cells.push(match &entry.git {
                Some(code) => {
                    let (icon, color) = git_marker(code, theme);
                    Cell::from(Line::from(Span::styled(format!("{icon} "), Style::new().fg(color))))
                }
                None => Cell::from("  "),
            });
        }
        let row = Row::new(cells);
        rows.push(if selected_row { row.style(Style::new().bg(theme.surface0)) } else { row });
    }
    let table = Table::new(rows, constraints)
        .style(Style::new().bg(theme.base))
        .column_spacing(1);
    f.render_widget(table, list);

    if interactive {
        for row in 0..end.saturating_sub(offset) {
            let rect = Rect::new(list.x, list.y + row as u16, list.width, 1);
            hits.push((rect, Hit::Row(index, offset + row)));
        }
    }
}

fn visible_offset(cursor: usize, current: usize, total: usize, height: usize) -> usize {
    if total == 0 || height == 0 {
        return 0;
    }
    let max_offset = total.saturating_sub(height);
    let mut offset = current.min(max_offset);
    if cursor < offset {
        offset = cursor;
    } else if cursor >= offset + height {
        offset = (cursor + 1 - height).min(max_offset);
    }
    offset
}

fn git_marker(code: &str, theme: Theme) -> (&'static str, Color) {
    if code == "??" {
        ("\u{f059}", theme.overlay)
    } else if code == "•" {
        ("\u{f111}", theme.peach)
    } else if code.contains('U') || code == "AA" || code == "DD" {
        ("\u{f071}", theme.red)
    } else if code.starts_with('D') || code.ends_with('D') {
        ("\u{f1f8}", theme.red)
    } else if code.starts_with('A') {
        ("\u{f067}", theme.green)
    } else if code.starts_with('R') || code.starts_with('C') {
        ("\u{f0c5}", theme.teal)
    } else if code.contains('M') {
        ("\u{f040}", theme.peach)
    } else {
        ("\u{f111}", theme.subtext)
    }
}

fn draw_gap(f: &mut Frame, area: Rect, theme: Theme) {
    f.render_widget(Block::new().style(Style::new().bg(theme.base)), area);
    let mid = area.height / 2;
    let mut lines = Vec::with_capacity(area.height as usize);
    for row in 0..area.height {
        if row == mid {
            lines.push(Line::from(Span::styled("⇅", Style::new().fg(theme.accent))));
        } else {
            lines.push(Line::from(Span::styled("┊", Style::new().fg(theme.surface1))));
        }
    }
    f.render_widget(Paragraph::new(lines).style(Style::new().bg(theme.base)), area);
}

fn draw_footer(
    f: &mut Frame,
    area: Rect,
    theme: Theme,
    message: Option<&Message>,
    converting: bool,
    interactive: bool,
    hits: &mut Vec<(Rect, Hit)>,
) {
    f.render_widget(Block::new().style(Style::new().bg(theme.mantle)), area);
    if area.width < 12 {
        return;
    }
    let mut x = area.x + 1;
    let prefix = Line::from(vec![
        Span::styled("↑↓", Style::new().fg(theme.accent)),
        Span::styled(" 浏览  ", Style::new().fg(theme.overlay)),
        Span::styled("Space", Style::new().fg(theme.accent)),
        Span::styled(" 选中  ", Style::new().fg(theme.overlay)),
        Span::styled("Tab", Style::new().fg(theme.accent)),
        Span::styled(" 切窗 ", Style::new().fg(theme.overlay)),
        // 转音频的时候在这儿挂着一个小音符喵~
        Span::styled(
            if converting { "  \u{f001} 转换中 " } else { "" },
            Style::new().fg(theme.accent2),
        ),
    ]);
    let prefix_width = prefix.width() as u16;
    if prefix_width + 4 < area.width {
        f.render_widget(
            Paragraph::new(prefix).style(Style::new().bg(theme.mantle)),
            Rect::new(x, area.y, prefix_width, 1),
        );
        x += prefix_width + 1;
    }

    let hints = [
        (Hint::Search, "/", "搜索"),
        (Hint::Bookmarks, "b", "书签"),
        (Hint::Menu, "m", "菜单"),
        (Hint::Settings, "F2", "设置"),
        (Hint::Help, "?", "帮助"),
        (Hint::Quit, "q", "退出"),
    ];
    for (hint, key, label) in hints {
        let chip = Line::from(vec![
            Span::raw(" "),
            Span::styled(key, Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
            Span::raw(" "),
            Span::styled(label, Style::new().fg(theme.subtext)),
            Span::raw(" "),
        ]);
        let width = chip.width() as u16;
        if x + width + 1 >= area.right() {
            break;
        }
        let rect = Rect::new(x, area.y, width, 1);
        f.render_widget(Paragraph::new(chip).style(Style::new().bg(theme.surface0)), rect);
        if interactive {
            hits.push((rect, Hit::Hint(hint)));
        }
        x += width + 1;
    }

    if let Some(message) = message {
        let remaining = area.right().saturating_sub(x + 1);
        if remaining >= 10 {
            let icon = if message.error { "\u{f071}" } else { "\u{f00c}" };
            let mut text = fsx::clean(&message.text);
            let mut width = Line::from(format!("{icon} {text}")).width() as u16;
            let mut cut = false;
            while width + 2 > remaining && !text.is_empty() {
                text.pop();
                cut = true;
                width = Line::from(format!("{icon} {text}…")).width() as u16;
            }
            if cut {
                text.push('…');
            }
            let content = Line::from(vec![
                Span::raw(" "),
                Span::styled(format!("{icon} "), Style::new().fg(if message.error { theme.red } else { theme.green })),
                Span::styled(text, Style::new().fg(if message.error { theme.red } else { theme.subtext })),
                Span::raw(" "),
            ]);
            let width = (content.width() as u16).min(remaining);
            let rect = Rect::new(area.right() - width, area.y, width, 1);
            f.render_widget(
                Paragraph::new(content).alignment(Alignment::Right).style(Style::new().bg(theme.surface0)),
                rect,
            );
        }
    }
}

pub(crate) fn pretty_path(path: &Path) -> String {
    let text = if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        if let Ok(rest) = path.strip_prefix(&home) {
            if rest.as_os_str().is_empty() {
                "~".into()
            } else {
                format!("~/{}", rest.display())
            }
        } else {
            path.display().to_string()
        }
    } else {
        path.display().to_string()
    };
    fsx::clean(&text)
}

pub(crate) fn fit_path(path: &str, max_width: u16) -> String {
    if Line::from(path).width() <= max_width as usize {
        return path.to_string();
    }
    let mut tail: Vec<char> = path.chars().rev().take(max_width.saturating_sub(1) as usize).collect();
    tail.reverse();
    let mut out: String = tail.into_iter().collect();
    while Line::from(format!("…{out}")).width() > max_width as usize && !out.is_empty() {
        out.remove(0);
    }
    format!("…{out}")
}

pub(crate) fn file_color(kind: Kind, theme: Theme) -> Color {
    match kind {
        Kind::Dir => theme.blue,
        Kind::DirConfig | Kind::Config | Kind::License | Kind::Env | Kind::Key => theme.yellow,
        Kind::DirGit | Kind::Git | Kind::Rust | Kind::Make | Kind::Package | Kind::Presentation => theme.peach,
        Kind::DirKey => theme.yellow,
        Kind::DirDownload | Kind::DirMusic | Kind::DirNode | Kind::Audio | Kind::Shell | Kind::Exec => theme.green,
        Kind::DirDocument | Kind::DirDesktop | Kind::Typescript | Kind::Css | Kind::Document | Kind::Markdown => {
            theme.blue
        }
        Kind::DirImage | Kind::Image | Kind::Font | Kind::DirHome => theme.accent2,
        Kind::DirVideo | Kind::Video => theme.accent,
        Kind::DirBuild | Kind::Cpp | Kind::Html => theme.peach,
        Kind::DirSource | Kind::Link | Kind::Go | Kind::Database | Kind::Sql | Kind::Disk => theme.teal,
        Kind::DirArchive | Kind::Archive => theme.yellow,
        Kind::DirTemp | Kind::Lock | Kind::Log | Kind::Binary => theme.overlay,
        Kind::Source => theme.green,
        Kind::Python | Kind::Javascript => theme.yellow,
        Kind::Java | Kind::Ruby | Kind::Cert | Kind::Pdf => theme.red,
        Kind::Php => theme.accent,
        Kind::Lua | Kind::C => theme.blue,
        Kind::Docker | Kind::CMake => theme.blue,
        Kind::Spreadsheet | Kind::Csv => theme.green,
        Kind::Text | Kind::Generic => theme.subtext,
    }
}

pub(crate) fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width.saturating_sub(2)).max(1);
    let height = height.min(area.height.saturating_sub(2)).max(1);
    Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    )
}

pub(crate) fn shadow(f: &mut Frame, target: Rect, bounds: Rect, theme: Theme) {
    let rect = Rect::new(target.x + 1, target.y + 1, target.width, target.height).intersection(bounds);
    f.render_widget(Block::new().style(Style::new().bg(theme.crust)), rect);
}

pub(crate) fn dialog_block(title: &str, theme: Theme, accent: Color) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.surface1))
        .style(Style::new().bg(theme.base).fg(theme.text))
        .title_top(popup_title(title, theme, accent))
}

pub(crate) fn popup_title(text: &str, theme: Theme, accent: Color) -> Line<'static> {
    Line::from(vec![
        Span::raw(" "),
        Span::styled("\u{f005} ", Style::new().fg(accent)),
        Span::styled(text.to_string(), Style::new().fg(theme.subtext).add_modifier(Modifier::BOLD)),
        Span::raw(" "),
    ])
}
