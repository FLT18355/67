// 信息与压缩的悬浮卡片喵~ 详情要细，压缩要顺手
use crate::archive::{self, CompressFormat};
use crate::fsx;
use crate::state::{BatchModal, ChmodModal, CompressModal, DirSizes, Hit, InfoModal, MultiInfoModal};
use crate::theme::Theme;
use crate::ui::{centered, dialog_block, fit_path, pretty_path, shadow};
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

pub fn draw_info(
    f: &mut Frame,
    modal: &InfoModal,
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
    sizes: &mut DirSizes,
) {
    let width = 80u16.min(area.width.saturating_sub(4)).max(36);
    let height = 27u16.min(area.height.saturating_sub(2)).max(8);
    let rect = centered(area, width, height);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let foot = Line::from(" ↑↓ 滚动 · Esc / i 关闭 ")
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.overlay));
    let block = dialog_block("详细信息", theme, theme.accent2).title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 5 || inner.width < 20 {
        return;
    }
    if let Some(err) = &modal.error {
        f.render_widget(
            Paragraph::new(Span::styled(format!("  {err}"), Style::new().fg(theme.red)))
                .style(Style::new().bg(theme.base)),
            inner,
        );
        return;
    }
    let Some(info) = &modal.info else { return };

    let hero = Rect::new(inner.x, inner.y, inner.width, 3.min(inner.height));
    f.render_widget(Block::new().style(Style::new().bg(theme.mantle)), hero);
    f.render_widget(
        Paragraph::new(vec![
            Line::from(vec![
                Span::raw(" "),
                Span::styled(
                    format!("{}  ", fsx::glyph(info.icon_kind)),
                    Style::new().fg(crate::ui::file_color(info.icon_kind, theme)).add_modifier(Modifier::BOLD),
                ),
                Span::styled(info.name.clone(), Style::new().fg(theme.text).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::raw("   "),
                Span::styled(
                    fit_path(&pretty_path(&modal.path), inner.width.saturating_sub(6)),
                    Style::new().fg(theme.overlay),
                ),
            ]),
        ])
        .style(Style::new().bg(theme.mantle)),
        hero,
    );

    let mut lines = Vec::new();
    lines.push(section("基础", theme));
    lines.push(kv("类型", &info.kind, theme.text, theme));
    if info.is_dir {
        // 文件夹要钻进去慢慢数，数好了再把重量贴上来喵~
        let (text, color) = match sizes.size_of(&modal.path) {
            Some(bytes) => (format!("{} · {} 字节 · 递归统计", fsx::human_size(bytes), bytes), theme.accent2),
            None => ("统计中… 稍等一下喵".to_string(), theme.overlay),
        };
        lines.push(kv("大小", &text, color, theme));
    } else {
        let size_value = format!("{} · {} 字节", info.size_text, info.size);
        lines.push(kv("大小", &size_value, theme.text, theme));
    }
    if let Some(target) = &info.target {
        lines.push(kv("链接目标", &target.to_string_lossy(), theme.blue, theme));
    }
    if let Some(count) = info.children {
        lines.push(kv("直接子项", &format!("{count} 个"), theme.text, theme));
    }
    lines.push(Line::from(""));
    lines.push(section("权限", theme));
    lines.push(Line::from(vec![
        Span::styled(label_pad("模式"), Style::new().fg(theme.overlay)),
        Span::styled(info.mode_text.clone(), Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled(format!("   八进制 {}", info.mode_octal), Style::new().fg(theme.accent2)),
    ]));
    lines.push(kv("所有者", &format!("{}  (uid {})", info.owner, info.uid), theme.text, theme));
    lines.push(kv("用户组", &format!("{}  (gid {})", info.group, info.gid), theme.text, theme));
    lines.push(Line::from(""));
    lines.push(section("时间", theme));
    lines.push(kv("修改", &info.modified, theme.subtext, theme));
    lines.push(kv("访问", &info.accessed, theme.subtext, theme));
    lines.push(kv("创建", &info.created, theme.subtext, theme));
    lines.push(Line::from(""));
    lines.push(section("存储", theme));
    lines.push(kv("inode", &info.inode.to_string(), theme.text, theme));
    lines.push(kv("硬链接", &info.links.to_string(), theme.text, theme));
    lines.push(kv("设备", &info.device.to_string(), theme.text, theme));
    lines.push(kv(
        "占用",
        &format!("{} 字节 · {} 块 × {} 字节", info.blocks * info.block_size, info.blocks, info.block_size),
        theme.text,
        theme,
    ));

    let body = Rect::new(
        inner.x,
        inner.y + hero.height,
        inner.width,
        inner.height.saturating_sub(hero.height + 1),
    );
    f.render_widget(
        Paragraph::new(lines)
            .style(Style::new().bg(theme.base))
            .scroll((modal.scroll, 0)),
        body,
    );
    let close = Rect::new(inner.right().saturating_sub(11), inner.bottom() - 1, 11, 1);
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" Esc ", Style::new().fg(theme.base).bg(theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" 关闭 ", Style::new().fg(theme.subtext)),
        ]))
        .alignment(Alignment::Center)
        .style(Style::new().bg(theme.base)),
        close,
    );
    hits.push((close, Hit::InfoClose));
}

fn section(title: &str, theme: Theme) -> Line<'static> {
    Line::from(vec![
        Span::styled("  ", Style::new()),
        Span::styled(format!("✦ {title}"), Style::new().fg(theme.accent2).add_modifier(Modifier::BOLD)),
    ])
}

fn kv(label: &str, value: &str, color: Color, theme: Theme) -> Line<'static> {
    Line::from(vec![
        Span::styled(label_pad(label), Style::new().fg(theme.overlay)),
        Span::styled(value.to_string(), Style::new().fg(color)),
    ])
}

fn label_pad(label: &str) -> String {
    let width: usize = label
        .chars()
        .map(|ch| if (ch as u32) >= 0x2e80 { 2 } else { 1 })
        .sum();
    format!("  {label}{}", " ".repeat(10usize.saturating_sub(width)))
}

pub fn draw_compress(
    f: &mut Frame,
    dialog: &CompressModal,
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let width = 78u16.min(area.width.saturating_sub(4)).max(40);
    let height = 18u16.min(area.height.saturating_sub(2)).max(10);
    let rect = centered(area, width, height);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let title = format!("压缩 · {} 个项目", dialog.sources.len());
    let foot = Line::from(" Enter 开始 · ↑↓ 换格式 · Esc 取消 ")
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.overlay));
    let block = dialog_block(&title, theme, theme.accent2).title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 12 || inner.width < 30 {
        return;
    }

    let base_line = Line::from(vec![
        Span::raw(" "),
        Span::styled("\u{f07b} ", Style::new().fg(theme.blue)),
        Span::styled(pretty_path(&dialog.base), Style::new().fg(theme.subtext)),
    ]);
    let source_line = Line::from(vec![
        Span::raw(" "),
        Span::styled("\u{f0c5} ", Style::new().fg(theme.overlay)),
        Span::styled(source_summary(&dialog.sources), Style::new().fg(theme.overlay)),
    ]);
    f.render_widget(
        Paragraph::new(vec![base_line, source_line, Line::from("")])
            .style(Style::new().bg(theme.mantle)),
        Rect::new(inner.x, inner.y, inner.width, 3.min(inner.height)),
    );
    f.render_widget(
        Paragraph::new(Span::styled("  压缩包名称", Style::new().fg(theme.overlay)))
            .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, inner.y + 3, inner.width, 1),
    );
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" "),
            Span::styled("输出：", Style::new().fg(theme.overlay)),
            Span::styled(
                archive::filename(&dialog.chars.iter().collect::<String>(), dialog.format),
                Style::new().fg(theme.accent2).add_modifier(Modifier::BOLD),
            ),
        ]))
        .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, inner.y + 7, inner.width, 1),
    );
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" "),
            Span::styled("✦ 格式 ", Style::new().fg(theme.accent2).add_modifier(Modifier::BOLD)),
            Span::styled("用 ↑↓ 切换，选中的格式会显示在名字后面", Style::new().fg(theme.overlay)),
        ]))
        .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, inner.y + 9, inner.width, 1),
    );

    let field = Rect::new(inner.x + 1, inner.y + 4, inner.width.saturating_sub(2), 3);
    let field_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.surface2))
        .style(Style::new().bg(theme.mantle));
    let field_inner = field_block.inner(field);
    f.render_widget(field_block, field);
    let before: String = dialog.chars[..dialog.cursor.min(dialog.chars.len())].iter().collect();
    let at = dialog.chars.get(dialog.cursor).copied();
    let after: String = dialog.chars[(dialog.cursor + usize::from(at.is_some())).min(dialog.chars.len())..]
        .iter()
        .collect();
    let mut spans = vec![Span::styled(before, Style::new().fg(theme.text))];
    match at {
        Some(ch) => spans.push(Span::styled(ch.to_string(), Style::new().bg(theme.accent).fg(theme.base))),
        None => spans.push(Span::styled(" ", Style::new().bg(theme.accent).fg(theme.base))),
    }
    spans.push(Span::styled(after, Style::new().fg(theme.text)));
    f.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::new().bg(theme.mantle)),
        Rect::new(field_inner.x, field_inner.y, field_inner.width, 1),
    );

    let chips_y = inner.y + 10;
    let mut x = inner.x + 1;
    for (index, format) in CompressFormat::ALL.iter().enumerate() {
        let label = format!(" {} ", format.label());
        let chip_width = Line::from(label.clone()).width() as u16;
        if x + chip_width > inner.right() - 1 {
            break;
        }
        let selected = *format == dialog.format;
        let available = format.available();
        let bg = if selected {
            theme.accent
        } else if available {
            theme.surface0
        } else {
            theme.base
        };
        let fg = if selected {
            theme.base
        } else if available {
            theme.subtext
        } else {
            theme.overlay
        };
        let chip = Rect::new(x, chips_y, chip_width, 1);
        f.render_widget(
            Paragraph::new(label)
                .alignment(Alignment::Center)
                .style(Style::new().bg(bg).fg(fg).add_modifier(Modifier::BOLD)),
            chip,
        );
        hits.push((chip, Hit::CompressFormat(index)));
        x += chip_width + 1;
    }
    let hint = format!(
        "{} · {}",
        dialog.format.hint(),
        if dialog.format.available() { "工具就绪" } else { "缺少系统工具，换一个吧" }
    );
    f.render_widget(
        Paragraph::new(Span::styled(format!("  {hint}"), Style::new().fg(theme.overlay)))
            .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, inner.y + 11, inner.width, 1),
    );

    if let Some(err) = &dialog.error {
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("  \u{f071} ", Style::new().fg(theme.red)),
                Span::styled(fsx::clean(err), Style::new().fg(theme.red)),
            ]))
            .style(Style::new().bg(theme.base)),
            Rect::new(inner.x, inner.bottom().saturating_sub(2), inner.width, 1),
        );
    }
    let buttons = Rect::new(inner.x + 1, inner.bottom() - 1, inner.width.saturating_sub(2), 1);
    let start = "  开始压缩 (Enter)  ";
    let cancel = "  取消 (Esc)  ";
    let start_width = Line::from(start).width() as u16;
    let cancel_width = Line::from(cancel).width() as u16;
    if buttons.width >= start_width + cancel_width + 2 {
        let start_rect = Rect::new(buttons.right().saturating_sub(start_width + cancel_width + 1), buttons.y, start_width, 1);
        let cancel_rect = Rect::new(buttons.right().saturating_sub(cancel_width), buttons.y, cancel_width, 1);
        f.render_widget(
            Paragraph::new(start)
                .alignment(Alignment::Center)
                .style(Style::new().bg(theme.accent).fg(theme.base).add_modifier(Modifier::BOLD)),
            start_rect,
        );
        f.render_widget(
            Paragraph::new(cancel)
                .alignment(Alignment::Center)
                .style(Style::new().bg(theme.surface0).fg(theme.subtext)),
            cancel_rect,
        );
        hits.push((start_rect, Hit::CompressStart));
        hits.push((cancel_rect, Hit::CompressCancel));
    }
}

fn source_summary(sources: &[std::path::PathBuf]) -> String {
    let names: Vec<String> = sources
        .iter()
        .take(2)
        .map(|path| fsx::clean(&path.file_name().unwrap_or_default().to_string_lossy()))
        .collect();
    if sources.len() > 2 {
        format!("{} … 还有 {} 个", names.join(" · "), sources.len() - 2)
    } else {
        names.join(" · ")
    }
}

pub fn draw_multi_info(
    f: &mut Frame,
    modal: &MultiInfoModal,
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let width = 76u16.min(area.width.saturating_sub(4)).max(40);
    let height = 26u16.min(area.height.saturating_sub(2)).max(10);
    let rect = centered(area, width, height);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let foot = Line::from(" ↑↓ 滚动 · Esc / i 关闭 ")
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.overlay));
    let block = dialog_block(&format!("选中详情 · {} 项", modal.paths.len()), theme, theme.accent2)
        .title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 7 || inner.width < 24 {
        return;
    }

    let summary = &modal.summary;
    let hero = Rect::new(inner.x, inner.y, inner.width, 4.min(inner.height));
    f.render_widget(Block::new().style(Style::new().bg(theme.mantle)), hero);
    f.render_widget(
        Paragraph::new(vec![
            Line::from(vec![
                Span::raw("  "),
                Span::styled("总大小  ", Style::new().fg(theme.overlay)),
                Span::styled(
                    if modal.pending {
                        "统计中…".to_string()
                    } else {
                        fsx::human_size(summary.bytes)
                    },
                    Style::new().fg(theme.accent2).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    if modal.pending { String::new() } else { format!("   {} 字节", summary.bytes) },
                    Style::new().fg(theme.overlay),
                ),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled(format!("{} 个文件", summary.files), Style::new().fg(theme.text)),
                Span::styled("  ·  ", Style::new().fg(theme.surface2)),
                Span::styled(format!("{} 个文件夹", summary.dirs), Style::new().fg(theme.text)),
                Span::styled("  ·  ", Style::new().fg(theme.surface2)),
                Span::styled(format!("{} 个链接", summary.links), Style::new().fg(theme.text)),
                if summary.missing > 0 {
                    Span::styled(format!("  ·  {} 个不见啦", summary.missing), Style::new().fg(theme.red))
                } else {
                    Span::raw("")
                },
            ]),
            Line::from(Span::styled(
                format!("  共选中 {} 项，目录大小会递归统计", modal.paths.len()),
                Style::new().fg(theme.overlay),
            )),
        ])
        .style(Style::new().bg(theme.mantle)),
        hero,
    );

    let body_top = hero.bottom() + 1;
    let body_height = inner.bottom().saturating_sub(body_top + 1);
    if body_height == 0 {
        return;
    }
    let mut lines = Vec::with_capacity(modal.paths.len());
    for path in &modal.paths {
        let is_dir = path.is_dir();
        let icon = if is_dir { fsx::glyph(fsx::Kind::Dir) } else { fsx::glyph(fsx::Kind::Text) };
        lines.push(Line::from(vec![
            Span::styled("  ", Style::new()),
            Span::styled(
                format!("{icon}  "),
                Style::new().fg(if is_dir { theme.blue } else { theme.subtext }),
            ),
            Span::styled(
                fit_path(&fsx::clean(&pretty_path(path)), inner.width.saturating_sub(8)),
                Style::new().fg(theme.text),
            ),
        ]));
    }
    f.render_widget(
        Paragraph::new(lines)
            .style(Style::new().bg(theme.base))
            .scroll((modal.scroll, 0)),
        Rect::new(inner.x, body_top, inner.width, body_height),
    );
    let close = Rect::new(inner.right().saturating_sub(11), inner.bottom() - 1, 11, 1);
    f.render_widget(
        Paragraph::new(" Esc 关闭 ")
            .alignment(Alignment::Center)
            .style(Style::new().bg(theme.accent).fg(theme.base).add_modifier(Modifier::BOLD)),
        close,
    );
    hits.push((close, Hit::InfoClose));
}


pub fn draw_chmod(
    f: &mut Frame,
    chmod: &ChmodModal,
    area: Rect,
    theme: Theme,
    _hits: &mut Vec<(Rect, Hit)>,
) {
    let width = 64u16.min(area.width.saturating_sub(4)).max(44);
    let height = 18u16.min(area.height.saturating_sub(2)).max(10);
    let rect = centered(area, width, height);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let foot = Line::from(" ←→↑↓ 选择 · 空格 切换 · r 递归 · Enter 应用 · Esc 取消 ")
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.overlay));
    let block = dialog_block(&format!("权限编辑 · {} 项", chmod.paths.len()), theme, theme.peach)
        .title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 10 || inner.width < 38 {
        return;
    }

    let name = chmod
        .paths
        .first()
        .map(|path| fsx::clean(&pretty_path(path)))
        .unwrap_or_default();
    let extra = if chmod.paths.len() > 1 { format!(" 等 {} 项", chmod.paths.len()) } else { String::new() };
    f.render_widget(
        Paragraph::new(Span::styled(
            format!("  {}", fit_path(&format!("{name}{extra}"), inner.width.saturating_sub(3))),
            Style::new().fg(theme.subtext),
        ))
        .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, inner.y, inner.width, 1),
    );

    let symbolic: String = (0..9)
        .map(|index| {
            if chmod.mode & (1 << (8 - index)) != 0 {
                ["r", "w", "x"][index % 3]
            } else {
                "-"
            }
        })
        .collect();
    let octal = format!("{:03o}", chmod.mode & 0o777);
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw("  "),
            Span::styled("权限  ", Style::new().fg(theme.overlay)),
            Span::styled(format!(" {octal} "), Style::new().bg(theme.peach).fg(theme.base).add_modifier(Modifier::BOLD)),
            Span::styled("   ", Style::new()),
            Span::styled(symbolic, Style::new().fg(theme.accent2).add_modifier(Modifier::BOLD)),
        ]))
        .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, inner.y + 2, inner.width, 1),
    );

    let labels = ["拥有者", "用户组", "其  他"];
    let headers = ["读", "写", "执行"];
    let grid_y = inner.y + 4;
    let label_width = 10u16;
    let cell_width = 7u16;
    for (column, header) in headers.iter().enumerate() {
        let x = inner.x + 2 + label_width + column as u16 * cell_width;
        f.render_widget(
            Paragraph::new(*header)
                .alignment(Alignment::Center)
                .style(Style::new().fg(theme.overlay)),
            Rect::new(x, grid_y, cell_width - 1, 1),
        );
    }
    for row in 0..3 {
        let y = grid_y + 1 + row as u16 * 2;
        f.render_widget(
            Paragraph::new(Span::styled(format!("  {}", labels[row]), Style::new().fg(theme.text)))
                .style(Style::new().bg(theme.base)),
            Rect::new(inner.x, y, label_width + 2, 1),
        );
        for column in 0..3 {
            let index = row * 3 + column;
            let selected = index == chmod.cursor;
            let enabled = chmod.mode & (1 << (8 - index)) != 0;
            let x = inner.x + 2 + label_width + column as u16 * cell_width;
            let cell = Rect::new(x, y, cell_width - 1, 1);
            let bg = if selected { theme.peach } else { theme.surface0 };
            let fg = if selected { theme.base } else if enabled { theme.green } else { theme.overlay };
            f.render_widget(
                Paragraph::new(Span::styled(
                    if enabled { "\u{f111}" } else { "\u{f10c}" },
                    Style::new().fg(fg).bg(bg),
                ))
                .alignment(Alignment::Center)
                .style(Style::new().bg(bg)),
                cell,
            );
        }
    }

    let toggle_y = inner.bottom().saturating_sub(3);
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw("  "),
            Span::styled(
                if chmod.recursive { "\u{f046} " } else { "\u{f096} " },
                Style::new().fg(if chmod.recursive { theme.green } else { theme.overlay }),
            ),
            Span::styled("递归应用到子项", Style::new().fg(theme.text)),
            Span::styled("  （按 r 切换）", Style::new().fg(theme.overlay)),
        ]))
        .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, toggle_y, inner.width, 1),
    );
    f.render_widget(
        Paragraph::new(Span::styled(
            "  符号位：拥有者 / 用户组 / 其他，每次只改选中的那一位喵~",
            Style::new().fg(theme.overlay),
        ))
        .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, toggle_y + 1, inner.width, 1),
    );
}

// 音频转换小卡片喵~ 一排格式药丸，选中就亮起来
pub fn draw_convert(
    f: &mut Frame,
    dialog: &crate::state::ConvertModal,
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let _ = hits;
    let width = 74u16.min(area.width.saturating_sub(4)).max(40);
    let height = 15u16.min(area.height.saturating_sub(2)).max(10);
    let rect = centered(area, width, height);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let title = format!("转音频格式 · {} 个文件", dialog.sources.len());
    let foot = Line::from(" Enter 开始 · ↑↓ 换格式 · Esc 取消 ")
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.overlay));
    let block = dialog_block(&title, theme, theme.accent2).title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 8 || inner.width < 30 {
        return;
    }

    let first = dialog
        .sources
        .first()
        .map(|path| fsx::clean(&path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()))
        .unwrap_or_default();
    let more = dialog.sources.len().saturating_sub(1);
    let head = Line::from(vec![
        Span::raw(" "),
        Span::styled("\u{f001} ", Style::new().fg(theme.accent2)),
        Span::styled(first, Style::new().fg(theme.text)),
        Span::styled(
            if more > 0 { format!("  等 {more} 个") } else { String::new() },
            Style::new().fg(theme.overlay),
        ),
    ]);
    let out = Line::from(vec![
        Span::raw(" "),
        Span::styled("\u{f07b} ", Style::new().fg(theme.blue)),
        Span::styled("输出到 ", Style::new().fg(theme.overlay)),
        Span::styled(pretty_path(&dialog.base), Style::new().fg(theme.subtext)),
    ]);
    f.render_widget(
        Paragraph::new(vec![head, out, Line::from("")]).style(Style::new().bg(theme.mantle)),
        Rect::new(inner.x, inner.y, inner.width, 3.min(inner.height)),
    );

    let mut x = inner.x + 1;
    let chips_y = inner.y + 4;
    for (index, format) in crate::media::AudioFormat::ALL.iter().enumerate() {
        let label = format!(" {} ", format.label());
        let chip_width = Line::from(label.clone()).width() as u16;
        if x + chip_width > inner.right() - 1 {
            break;
        }
        let selected = index == dialog.format;
        let (bg, fg) = if selected {
            (theme.accent, theme.base)
        } else {
            (theme.surface0, theme.subtext)
        };
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                label,
                Style::new().bg(bg).fg(fg).add_modifier(if selected { Modifier::BOLD } else { Modifier::empty() }),
            )))
            .style(Style::new().bg(bg)),
            Rect::new(x, chips_y, chip_width, 1),
        );
        x += chip_width + 1;
    }

    let note = crate::media::AudioFormat::ALL
        .get(dialog.format)
        .map(|format| format.note())
        .unwrap_or("");
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" "),
            Span::styled("\u{f025} ", Style::new().fg(theme.accent2)),
            Span::styled(note, Style::new().fg(theme.overlay)),
        ]))
        .style(Style::new().bg(theme.base)),
        Rect::new(inner.x, chips_y + 2, inner.width, 1),
    );

    if let Some(err) = &dialog.error {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                format!(" {err}"),
                Style::new().fg(theme.red),
            )))
            .style(Style::new().bg(theme.base)),
            Rect::new(inner.x, chips_y + 3, inner.width, 1),
        );
    }
}


/// 批量重命名的小窗口喵~ 上面敲模式，下面实时看新名字
pub fn draw_batch(
    f: &mut Frame,
    dialog: &BatchModal,
    area: Rect,
    theme: Theme,
    hits: &mut Vec<(Rect, Hit)>,
) {
    let width = 84u16.min(area.width.saturating_sub(4)).max(44);
    // 窗口高度跟着预览条数长，预览少就不摆那么大的空壳喵~
    let rows = dialog.preview.len() + usize::from(dialog.error.is_some());
    let wanted = rows.max(1) as u16 + 9;
    let height = wanted.min(24).min(area.height.saturating_sub(2)).max(10);
    let rect = centered(area, width, height);
    shadow(f, rect, area, theme);
    f.render_widget(Clear, rect);
    let kind = if dialog.is_dir { "文件夹" } else { "文件" };
    let title = format!("批量重命名 · {} 个{kind}", dialog.paths.len());
    let foot = Line::from(" Enter 应用 · Esc 取消 ")
        .alignment(Alignment::Right)
        .style(Style::new().fg(theme.overlay));
    let block = dialog_block(&title, theme, theme.accent).title_bottom(foot);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    if inner.height < 7 || inner.width < 34 {
        return;
    }

    // 输入框：跟其它小窗口一样的光标画法喵~
    let field = Rect::new(inner.x + 1, inner.y + 1, inner.width.saturating_sub(2), 1);
    f.render_widget(Block::new().style(Style::new().bg(theme.surface0)), field);
    let before: String = dialog.chars[..dialog.cursor.min(dialog.chars.len())].iter().collect();
    let at = dialog.chars.get(dialog.cursor).copied();
    let after: String = dialog.chars[(dialog.cursor + usize::from(at.is_some())).min(dialog.chars.len())..]
        .iter()
        .collect();
    let mut spans = vec![
        Span::styled("  \u{f044}  ", Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled(before, Style::new().fg(theme.text)),
    ];
    match at {
        Some(ch) => spans.push(Span::styled(ch.to_string(), Style::new().bg(theme.accent).fg(theme.base))),
        None => {
            spans.push(Span::styled(" ", Style::new().bg(theme.accent).fg(theme.base)));
            if dialog.chars.is_empty() {
                spans.push(Span::styled(
                    "  写个模式吧，比如 {n} 或 {20}",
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

    // 一句小抄：能用的小指令都摆出来喵~
    let tip_y = field.bottom();
    if tip_y < inner.bottom() {
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("  {n}", Style::new().fg(theme.accent2)),
                Span::styled(" 序号 ", Style::new().fg(theme.overlay)),
                Span::styled("{20}", Style::new().fg(theme.accent2)),
                Span::styled(" 补零到两位 ", Style::new().fg(theme.overlay)),
                Span::styled("{200:5}", Style::new().fg(theme.accent2)),
                Span::styled(" 从 5 开始 ", Style::new().fg(theme.overlay)),
                Span::styled("{name}", Style::new().fg(theme.accent2)),
                Span::styled(" 原名 ", Style::new().fg(theme.overlay)),
                Span::styled("{ext}", Style::new().fg(theme.accent2)),
                Span::styled(" 后缀 ", Style::new().fg(theme.overlay)),
                Span::styled("{count}", Style::new().fg(theme.accent2)),
                Span::styled(" 总数 ", Style::new().fg(theme.overlay)),
            ]))
            .style(Style::new().bg(theme.base)),
            Rect::new(inner.x, tip_y, inner.width, 1),
        );
    }

    let divider_y = tip_y + 1;
    if divider_y < inner.bottom() {
        f.render_widget(
            Paragraph::new(Span::styled(
                "─".repeat(inner.width.saturating_sub(2) as usize),
                Style::new().fg(theme.surface1),
            ))
            .style(Style::new().bg(theme.base)),
            Rect::new(inner.x + 1, divider_y, inner.width.saturating_sub(2), 1),
        );
    }

    let list_y = divider_y + 1;
    let list_height = inner.bottom().saturating_sub(list_y) as usize;
    if list_height == 0 {
        return;
    }
    let mut lines: Vec<Line> = Vec::with_capacity(list_height);
    if let Some(err) = &dialog.error {
        lines.push(Line::from(vec![
            Span::styled("  \u{f071}  ", Style::new().fg(theme.red)),
            Span::styled(err.clone(), Style::new().fg(theme.red)),
        ]));
    }
    for (old, new) in dialog.preview.iter().take(list_height.saturating_sub(lines.len())) {
        let changed = old != new;
        let color = if changed { theme.green } else { theme.overlay };
        let arrow = if changed { "\u{f061}" } else { "\u{f061}" };
        lines.push(Line::from(vec![
            Span::styled("  ", Style::new()),
            Span::styled(fit_path(old, inner.width / 2 - 3), Style::new().fg(theme.subtext)),
            Span::styled(format!(" {arrow} "), Style::new().fg(theme.surface2)),
            Span::styled(fit_path(new, inner.width / 2 - 3), Style::new().fg(color).add_modifier(Modifier::BOLD)),
        ]));
    }
    f.render_widget(
        Paragraph::new(lines).style(Style::new().bg(theme.base)),
        Rect::new(inner.x, list_y, inner.width, list_height as u16),
    );

    // 鼠标党的小按钮喵~
    let button_y = inner.bottom().saturating_sub(1);
    if button_y > list_y && inner.height > 4 {
        let ok = Rect::new(inner.right().saturating_sub(16), button_y, 9, 1);
        let cancel = Rect::new(inner.right().saturating_sub(6), button_y, 5, 1);
        f.render_widget(
            Paragraph::new(" 应用 ")
                .alignment(Alignment::Center)
                .style(Style::new().bg(theme.green).fg(theme.base).add_modifier(Modifier::BOLD)),
            ok,
        );
        f.render_widget(
            Paragraph::new(" 取消 ")
                .alignment(Alignment::Center)
                .style(Style::new().bg(theme.surface1).fg(theme.subtext)),
            cancel,
        );
        hits.push((ok, Hit::BatchApply));
        hits.push((cancel, Hit::BatchCancel));
    }
}
