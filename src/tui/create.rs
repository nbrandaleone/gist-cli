use crate::github::CreateGistInput;
use crate::tui::styles::*;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

#[derive(Default, Clone)]
pub struct CreateFormState {
    pub description: String,
    pub filename: String,
    pub content: String,
    pub public: bool,
    pub focus_index: usize, // 0=description, 1=filename, 2=content, 3=public toggle
}

const NUM_FIELDS: usize = 4;

impl CreateFormState {
    pub fn new() -> Self {
        Self {
            description: String::new(),
            filename: String::new(),
            content: String::new(),
            public: false,
            focus_index: 0,
        }
    }

    pub fn next_field(&mut self) {
        self.focus_index = (self.focus_index + 1) % NUM_FIELDS;
    }

    pub fn prev_field(&mut self) {
        self.focus_index = (self.focus_index + NUM_FIELDS - 1) % NUM_FIELDS;
    }

    pub fn toggle_public(&mut self) {
        self.public = !self.public;
    }

    pub fn handle_char(&mut self, c: char) {
        match self.focus_index {
            0 => self.description.push(c),
            1 => self.filename.push(c),
            2 => self.content.push(c),
            _ => {}
        }
    }

    pub fn handle_backspace(&mut self) {
        match self.focus_index {
            0 => {
                self.description.pop();
            }
            1 => {
                self.filename.pop();
            }
            2 => {
                self.content.pop();
            }
            _ => {}
        }
    }

    pub fn handle_enter(&mut self) {
        if self.focus_index == 2 {
            self.content.push('\n');
        }
    }

    pub fn validate(&self) -> Result<CreateGistInput, String> {
        let filename = self.filename.trim().to_string();
        if filename.is_empty() {
            return Err("a filename is required".to_string());
        }
        if self.content.trim().is_empty() {
            return Err("gist content cannot be empty".to_string());
        }
        Ok(CreateGistInput {
            description: self.description.trim().to_string(),
            public: self.public,
            filename,
            content: self.content.clone(),
        })
    }
}

pub fn render_create_view(f: &mut Frame, area: Rect, form: &CreateFormState, err: Option<&str>) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Title
            Constraint::Length(3), // Description input
            Constraint::Length(3), // Filename input
            Constraint::Min(6),    // Content textarea
            Constraint::Length(2), // Public toggle
            Constraint::Length(2), // Error & help footer
        ])
        .split(area);

    // Title
    f.render_widget(
        Paragraph::new(Span::styled(" Create a new gist ", title_style())),
        chunks[0],
    );

    // Field 0: Description
    let desc_label = if form.focus_index == 0 {
        focused_label_style()
    } else {
        label_style()
    };
    let desc_title = if form.focus_index == 0 {
        "▸ Description"
    } else {
        "  Description"
    };
    let desc_display = if form.description.is_empty() && form.focus_index != 0 {
        "Short description (optional)".to_string()
    } else if form.focus_index == 0 {
        format!("{}_", form.description)
    } else {
        form.description.clone()
    };
    let desc_widget = Paragraph::new(desc_display).block(
        Block::default()
            .borders(Borders::ALL)
            .title(Span::styled(desc_title, desc_label)),
    );
    f.render_widget(desc_widget, chunks[1]);

    // Field 1: Filename
    let fn_label = if form.focus_index == 1 {
        focused_label_style()
    } else {
        label_style()
    };
    let fn_title = if form.focus_index == 1 {
        "▸ Filename"
    } else {
        "  Filename"
    };
    let fn_display = if form.filename.is_empty() && form.focus_index != 1 {
        "filename.txt".to_string()
    } else if form.focus_index == 1 {
        format!("{}_", form.filename)
    } else {
        form.filename.clone()
    };
    let fn_widget = Paragraph::new(fn_display).block(
        Block::default()
            .borders(Borders::ALL)
            .title(Span::styled(fn_title, fn_label)),
    );
    f.render_widget(fn_widget, chunks[2]);

    // Field 2: Content
    let content_label = if form.focus_index == 2 {
        focused_label_style()
    } else {
        label_style()
    };
    let content_title = if form.focus_index == 2 {
        "▸ Content"
    } else {
        "  Content"
    };
    let content_display = if form.content.is_empty() && form.focus_index != 2 {
        "Paste or type the gist content here...".to_string()
    } else if form.focus_index == 2 {
        format!("{}_", form.content)
    } else {
        form.content.clone()
    };
    let content_widget = Paragraph::new(content_display).block(
        Block::default()
            .borders(Borders::ALL)
            .title(Span::styled(content_title, content_label)),
    );
    f.render_widget(content_widget, chunks[3]);

    // Field 3: Toggle
    let toggle_style = if form.focus_index == 3 {
        focused_label_style()
    } else {
        label_style()
    };
    let toggle_text = if form.public {
        "[x] public (listed and searchable)"
    } else {
        "[ ] secret (only you can find it)"
    };
    let prefix = if form.focus_index == 3 { "▸ " } else { "  " };
    f.render_widget(
        Paragraph::new(Span::styled(
            format!("{}{}", prefix, toggle_text),
            toggle_style,
        )),
        chunks[4],
    );

    // Footer Error & Help
    let mut footer_lines = Vec::new();
    if let Some(err_msg) = err {
        footer_lines.push(Line::from(vec![
            Span::styled("Error: ", error_style()),
            Span::styled(err_msg, error_style()),
        ]));
    }
    footer_lines.push(Line::from(Span::styled(
        "tab/shift+tab: move · space: toggle public · ctrl+s: create · esc: cancel",
        help_style(),
    )));
    f.render_widget(Paragraph::new(footer_lines), chunks[5]);
}
