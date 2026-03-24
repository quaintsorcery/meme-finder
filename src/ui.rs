use chrono::{DateTime, Local};
use ratatui::{prelude::*, widgets::*};
use ratatui_image::{FilterType, Resize, StatefulImage};

use crate::{app::App, preview::PreviewContent};

pub fn render(app: &mut App, f: &mut Frame) {
    let layout = Layout::horizontal([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(f.area());

    render_list(app, f, layout[0]);
    render_preview(app, f, layout[1]);
}

fn render_list(app: &mut App, f: &mut Frame, area: Rect) {
    let items: Vec<ListItem> = app
        .files
        .iter()
        .map(|e| {
            ListItem::new(e.display_name()).style(if e.is_dir {
                Style::new().blue().bold()
            } else {
                Style::new().white()
            })
        })
        .collect();

    let list = List::new(items)
        .block(Block::bordered().title(format!(" {} ", app.current_dir.display())))
        .highlight_symbol("> ")
        .highlight_style(Style::new().bg(Color::Indexed(238)).bold());

    f.render_stateful_widget(list, area, &mut app.list_state);
}

fn render_preview(app: &mut App, f: &mut Frame, area: Rect) {
    let chunks = Layout::vertical([Constraint::Min(0), Constraint::Length(6)]).split(area);

    let preview_area = chunks[0];
    let info_area = chunks[1];

    let block = Block::bordered().title(" Preview ");
    let inner = block.inner(preview_area);

    match &mut app.preview.content {
        PreviewContent::None => f.render_widget(block, preview_area),
        PreviewContent::Loading => {
            f.render_widget(
                Paragraph::new("Loading...").centered().block(block),
                preview_area,
            );
        }
        PreviewContent::Text(t) => {
            f.render_widget(
                Paragraph::new(t.as_str())
                    .block(block)
                    .wrap(Wrap { trim: true }),
                preview_area,
            );
        }
        PreviewContent::Directory(files) => {
            let items: Vec<ListItem> = files
                .iter()
                .map(|e| {
                    ListItem::new(e.display_name()).fg(if e.is_dir {
                        Color::Blue
                    } else {
                        Color::Reset
                    })
                })
                .collect();
            f.render_widget(List::new(items).block(block), preview_area);
        }
        PreviewContent::Image(protocol) => {
            let image_widget =
                StatefulImage::new().resize(Resize::Scale(Some(FilterType::Triangle)));
            f.render_stateful_widget(image_widget, inner, protocol);
            f.render_widget(block, preview_area);
        }
        PreviewContent::Error(e) => {
            f.render_widget(
                Paragraph::new(format!("Error: {}", e))
                    .fg(Color::Red)
                    .block(block),
                preview_area,
            );
        }
    }

    if let Some(i) = app.list_state.selected() {
        if let Some(file) = app.files.get(i) {
            let size_kb = file.metadata.size as f64 / 1024.0;
            let date_str = file
                .metadata
                .modified
                .map(|t| {
                    let dt: DateTime<Local> = t.into();
                    dt.format("%Y-%m-%d %H:%M").to_string()
                })
                .unwrap_or_else(|| "Unknown".to_string());

            let info_text = vec![
                Line::from(vec![
                    Span::raw(" Name: "),
                    Span::styled(file.display_name(), Style::new().bold().yellow()),
                ]),
                Line::from(vec![
                    Span::raw(" Size: "),
                    Span::raw(format!("{:.2} KB", size_kb)),
                ]),
                Line::from(vec![Span::raw(" Mod:  "), Span::raw(date_str)]),
            ];

            f.render_widget(
                Paragraph::new(info_text).block(Block::bordered().title(" File Info ")),
                info_area,
            );
        }
    }
}
