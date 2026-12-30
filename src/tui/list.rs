use crate::github::Gist;
use crate::tui::styles::*;
use chrono::Local;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

/// Case-sensitive subsequence match: returns true when every character of
/// `needle` appears in `haystack` in order (not necessarily contiguously).
/// Callers lowercase both sides for case-insensitive matching. This
/// approximates the fuzzy filter used by the Go bubbles list.
fn fuzzy_match(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let mut needle_chars = needle.chars().peekable();
    for hc in haystack.chars() {
        match needle_chars.peek() {
            Some(&nc) if nc == hc => {
                needle_chars.next();
            }
            Some(_) => {}
            None => break,
        }
    }
    needle_chars.peek().is_none()
}

#[derive(Default)]
pub struct ListViewState {
    pub selected_index: usize,
    pub is_searching: bool,
    pub search_query: String,
}

impl ListViewState {
    pub fn filtered_gists<'a>(&self, gists: &'a [Gist]) -> Vec<&'a Gist> {
        if self.search_query.trim().is_empty() {
            return gists.iter().collect();
        }
        let q = self.search_query.to_lowercase();
        gists
            .iter()
            .filter(|g| {
                // Mirror the Go list's FilterValue: the title plus the file
                // names, matched with a fuzzy (subsequence) matcher like the
                // bubbles list uses.
                let haystack = format!("{} {}", g.title(), g.filenames().join(" ")).to_lowercase();
                fuzzy_match(&haystack, &q)
            })
            .collect()
    }

    pub fn move_up(&mut self, max_len: usize) {
        if max_len == 0 {
            self.selected_index = 0;
            return;
        }
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self, max_len: usize) {
        if max_len == 0 {
            self.selected_index = 0;
            return;
        }
        if self.selected_index + 1 < max_len {
            self.selected_index += 1;
        }
    }
}

pub fn render_list_view(
    f: &mut Frame,
    area: Rect,
    gists: &[Gist],
    state: &ListViewState,
    status: Option<&str>,
    err: Option<&str>,
) {
    let filtered = state.filtered_gists(gists);
    let total_items = filtered.len();
    let sel_idx = state.selected_index.min(total_items.saturating_sub(1));

    let search_height = if state.is_searching || !state.search_query.is_empty() {
        3
    } else {
        0
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),             // Header title
            Constraint::Length(search_height), // Search bar
            Constraint::Min(3),                // List items
            Constraint::Length(2),             // Footer status/error + help
        ])
        .split(area);

    // Header
    let header_text = Span::styled(" Your Gists ", title_style());
    f.render_widget(Paragraph::new(header_text), chunks[0]);

    // Search bar if active or query present
    if search_height > 0 {
        let title = if state.is_searching {
            " Search (press Esc to stop) "
        } else {
            " Filter "
        };
        let search_widget = Paragraph::new(format!("{}_", state.search_query))
            .block(Block::default().borders(Borders::ALL).title(title));
        f.render_widget(search_widget, chunks[1]);
    }

    // List rendering
    let items: Vec<ListItem> = filtered
        .iter()
        .enumerate()
        .map(|(idx, g)| {
            let visibility = if g.public { "public" } else { "secret" };
            let title_line = format!("{}  ·  {}", g.title(), visibility);
            let filenames = g.filenames().join(", ");
            let updated_str = g
                .updated_at
                .with_timezone(&Local)
                .format("%Y-%m-%d %H:%M")
                .to_string();
            let desc_line = format!("  {}  ·  updated {}", filenames, updated_str);

            let is_selected = idx == sel_idx;

            let line1_style = if is_selected {
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
            } else {
                Style::default().add_modifier(Modifier::BOLD)
            };

            let line2_style = meta_style();

            let prefix = if is_selected { "▸ " } else { "  " };

            let content = vec![
                Line::from(vec![
                    Span::styled(prefix, label_style()),
                    Span::styled(title_line, line1_style),
                ]),
                Line::from(vec![Span::styled(desc_line, line2_style)]),
            ];

            ListItem::new(content)
        })
        .collect();

    // Calculate scroll offset to ensure selected item is visible
    let visible_count = (chunks[2].height as usize) / 2; // 2 lines per item
    let scroll_offset = if visible_count > 0 && sel_idx >= visible_count {
        sel_idx - visible_count + 1
    } else {
        0
    };

    // Slice items for manual scrolling view
    let items_slice: Vec<ListItem> = items
        .into_iter()
        .skip(scroll_offset)
        .take(visible_count.max(1))
        .collect();

    let list_widget = List::new(items_slice).block(Block::default().borders(Borders::NONE));

    f.render_widget(list_widget, chunks[2]);

    // Footer
    let mut footer_lines = Vec::new();
    if let Some(err_msg) = err {
        footer_lines.push(Line::from(vec![
            Span::styled("Error: ", error_style()),
            Span::styled(err_msg, error_style()),
        ]));
    } else if let Some(status_msg) = status {
        footer_lines.push(Line::from(Span::styled(status_msg, status_style())));
    }

    let help_msg = if state.is_searching {
        "type search query · esc: clear filter · enter: apply"
    } else {
        "n: new gist · enter: view · r: refresh · /: search · q: quit"
    };
    footer_lines.push(Line::from(Span::styled(help_msg, help_style())));

    f.render_widget(Paragraph::new(footer_lines), chunks[3]);
}
