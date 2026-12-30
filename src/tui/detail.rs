use crate::github::Gist;
use crate::tui::highlight::HighlightingHelper;
use crate::tui::styles::*;
use chrono::Local;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

#[derive(Default)]
pub struct DetailViewState {
    pub scroll_offset: u16,
    // Updated on each render so scrolling can be clamped to the real content,
    // mirroring the way the Go version's viewport bounds its own offset.
    total_lines: u16,
    viewport_height: u16,
}

impl DetailViewState {
    /// The largest valid scroll offset given the current content and viewport.
    fn max_scroll(&self) -> u16 {
        self.total_lines.saturating_sub(self.viewport_height)
    }

    pub fn scroll_up(&mut self, amount: u16) {
        self.scroll_offset = self.scroll_offset.saturating_sub(amount);
    }

    pub fn scroll_down(&mut self, amount: u16) {
        self.scroll_offset = self
            .scroll_offset
            .saturating_add(amount)
            .min(self.max_scroll());
    }
}

pub fn render_detail_view(
    f: &mut Frame,
    area: Rect,
    gist: &Gist,
    state: &mut DetailViewState,
    highlighter: &HighlightingHelper,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Header
            Constraint::Length(1), // Meta
            Constraint::Min(3),    // Content pane
            Constraint::Length(1), // Footer help
        ])
        .split(area);

    // Header
    let header_text = Span::styled(format!(" {} ", gist.title()), detail_header_style());
    f.render_widget(Paragraph::new(header_text), chunks[0]);

    // Meta
    let visibility = if gist.public { "public" } else { "secret" };
    let created_str = gist
        .created_at
        .with_timezone(&Local)
        .format("%Y-%m-%d")
        .to_string();
    let meta_str = format!(
        "{} · {} file(s) · created {} · {}",
        visibility,
        gist.files.len(),
        created_str,
        gist.html_url
    );
    f.render_widget(
        Paragraph::new(Span::styled(meta_str, meta_style())),
        chunks[1],
    );

    // File Content Body
    let mut content_lines: Vec<Line<'static>> = Vec::new();

    if gist.files.is_empty() {
        content_lines.push(Line::from(Span::styled(
            "(this gist has no file content)",
            meta_style(),
        )));
    } else {
        for (name, file) in &gist.files {
            let lang_str = file
                .language
                .as_deref()
                .map(|l| format!("  ({})", l))
                .unwrap_or_default();

            content_lines.push(Line::from(vec![
                Span::styled(format!("── {}", name), label_style()),
                Span::styled(lang_str, meta_style()),
            ]));

            let file_content = file.content.as_deref().unwrap_or("");
            let lang = file.language.as_deref().unwrap_or("");
            let highlighted = highlighter.highlight_code(name, lang, file_content);

            content_lines.extend(highlighted.lines);
            content_lines.push(Line::from("")); // Blank line separator
        }
    }

    // Record the content/viewport sizes and clamp the offset so we can never
    // scroll past the end of the content into empty space.
    state.total_lines = content_lines.len() as u16;
    state.viewport_height = chunks[2].height;
    state.scroll_offset = state.scroll_offset.min(state.max_scroll());

    let body_paragraph = Paragraph::new(content_lines).scroll((state.scroll_offset, 0));

    f.render_widget(body_paragraph, chunks[2]);

    // Help Footer
    let help = "↑/↓/pgup/pgdn: scroll · esc/backspace: back · q: quit";
    f.render_widget(Paragraph::new(Span::styled(help, help_style())), chunks[3]);
}
