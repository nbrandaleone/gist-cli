pub mod create;
pub mod detail;
pub mod highlight;
pub mod list;
pub mod styles;

use crate::github::{Client, Gist};
use create::{render_create_view, CreateFormState};
use detail::{render_detail_view, DetailViewState};
use highlight::HighlightingHelper;
use list::{render_list_view, ListViewState};
use styles::*;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    text::{Line, Span},
    widgets::Paragraph,
    Terminal,
};
use std::time::Duration;
use tokio::sync::mpsc;

pub enum ViewState {
    Loading,
    List,
    Detail,
    Create,
    Creating,
}

pub enum AppEvent {
    Key(KeyEvent),
    GistsLoaded(Result<Vec<Gist>, String>),
    GistDetailLoaded(Result<Gist, String>),
    GistCreated(Result<Gist, String>),
    Tick,
}

pub struct App {
    pub client: Client,
    pub state: ViewState,
    pub gists: Vec<Gist>,
    pub list_state: ListViewState,
    pub detail_gist: Option<Gist>,
    pub detail_state: DetailViewState,
    pub create_form: CreateFormState,
    pub highlighter: HighlightingHelper,
    pub status: Option<String>,
    pub err: Option<String>,
    pub should_quit: bool,
    pub spinner_frame: usize,
}

impl App {
    pub fn new(client: Client) -> Self {
        Self {
            client,
            state: ViewState::Loading,
            gists: Vec::new(),
            list_state: ListViewState::default(),
            detail_gist: None,
            detail_state: DetailViewState::default(),
            create_form: CreateFormState::new(),
            highlighter: HighlightingHelper::new(),
            status: None,
            err: None,
            should_quit: false,
            spinner_frame: 0,
        }
    }

    pub async fn run<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let (tx, mut rx) = mpsc::channel::<AppEvent>(100);

        // Spawn event polling task
        let tx_event = tx.clone();
        tokio::spawn(async move {
            loop {
                if event::poll(Duration::from_millis(100)).unwrap_or(false) {
                    if let Ok(Event::Key(key)) = event::read() {
                        if tx_event.send(AppEvent::Key(key)).await.is_err() {
                            break;
                        }
                    }
                } else {
                    if tx_event.send(AppEvent::Tick).await.is_err() {
                        break;
                    }
                }
            }
        });

        // Trigger initial load
        self.load_gists(&tx);

        while !self.should_quit {
            terminal.draw(|f| self.render(f))?;

            if let Some(evt) = rx.recv().await {
                match evt {
                    AppEvent::Tick => {
                        self.spinner_frame = (self.spinner_frame + 1) % 4;
                    }
                    AppEvent::GistsLoaded(res) => match res {
                        Ok(gists) => {
                            let count = gists.len();
                            self.gists = gists;
                            self.state = ViewState::List;
                            self.err = None;
                            self.status = Some(format!("Loaded {} gist(s)", count));
                        }
                        Err(e) => {
                            self.err = Some(e);
                            self.state = ViewState::List;
                        }
                    },
                    AppEvent::GistDetailLoaded(res) => match res {
                        Ok(gist) => {
                            self.detail_gist = Some(gist);
                            self.detail_state = DetailViewState::default();
                            self.state = ViewState::Detail;
                            self.err = None;
                        }
                        Err(e) => {
                            self.err = Some(e);
                            self.state = ViewState::List;
                        }
                    },
                    AppEvent::GistCreated(res) => match res {
                        Ok(gist) => {
                            self.status = Some(format!("Created gist: {}", gist.html_url));
                            self.create_form = CreateFormState::new();
                            self.state = ViewState::Loading;
                            self.load_gists(&tx);
                        }
                        Err(e) => {
                            self.err = Some(e);
                            self.state = ViewState::Create;
                        }
                    },
                    AppEvent::Key(key) => {
                        self.handle_key(key, &tx);
                    }
                }
            }
        }

        Ok(())
    }

    fn load_gists(&self, tx: &mpsc::Sender<AppEvent>) {
        let client = self.client.clone();
        let tx = tx.clone();
        tokio::spawn(async move {
            let res = client.list_gists().await;
            let _ = tx.send(AppEvent::GistsLoaded(res)).await;
        });
    }

    fn load_detail(&self, id: String, tx: &mpsc::Sender<AppEvent>) {
        let client = self.client.clone();
        let tx = tx.clone();
        tokio::spawn(async move {
            let res = client.get_gist(&id).await;
            let _ = tx.send(AppEvent::GistDetailLoaded(res)).await;
        });
    }

    fn submit_create(&self, tx: &mpsc::Sender<AppEvent>) -> bool {
        match self.create_form.validate() {
            Ok(input) => {
                let client = self.client.clone();
                let tx = tx.clone();
                tokio::spawn(async move {
                    let res = client.create_gist(input).await;
                    let _ = tx.send(AppEvent::GistCreated(res)).await;
                });
                true
            }
            Err(_) => false,
        }
    }

    fn handle_key(&mut self, key: KeyEvent, tx: &mpsc::Sender<AppEvent>) {
        // Global quit shortcut
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }

        match self.state {
            ViewState::Loading | ViewState::Creating => {
                if key.code == KeyCode::Char('q') {
                    self.should_quit = true;
                }
            }
            ViewState::List => {
                if self.list_state.is_searching {
                    match key.code {
                        KeyCode::Esc => {
                            // Cancel filtering and clear the query, matching the
                            // Go list's Esc-to-clear behavior and the help text.
                            self.list_state.is_searching = false;
                            self.list_state.search_query.clear();
                            self.list_state.selected_index = 0;
                        }
                        KeyCode::Enter => {
                            // Accept the current filter but keep it applied.
                            self.list_state.is_searching = false;
                        }
                        KeyCode::Backspace => {
                            self.list_state.search_query.pop();
                            self.list_state.selected_index = 0;
                        }
                        KeyCode::Char(c) => {
                            self.list_state.search_query.push(c);
                            self.list_state.selected_index = 0;
                        }
                        _ => {}
                    }
                } else {
                    match key.code {
                        KeyCode::Char('q') => {
                            self.should_quit = true;
                        }
                        KeyCode::Char('/') => {
                            self.list_state.is_searching = true;
                        }
                        KeyCode::Char('n') => {
                            self.create_form = CreateFormState::new();
                            self.state = ViewState::Create;
                            self.err = None;
                            self.status = None;
                        }
                        KeyCode::Char('r') => {
                            self.state = ViewState::Loading;
                            self.err = None;
                            self.load_gists(tx);
                        }
                        KeyCode::Up => {
                            let len = self.list_state.filtered_gists(&self.gists).len();
                            self.list_state.move_up(len);
                        }
                        KeyCode::Down => {
                            let len = self.list_state.filtered_gists(&self.gists).len();
                            self.list_state.move_down(len);
                        }
                        KeyCode::Enter => {
                            let filtered = self.list_state.filtered_gists(&self.gists);
                            if !filtered.is_empty()
                                && self.list_state.selected_index < filtered.len()
                            {
                                let selected_id =
                                    filtered[self.list_state.selected_index].id.clone();
                                self.state = ViewState::Loading;
                                self.err = None;
                                self.load_detail(selected_id, tx);
                            }
                        }
                        _ => {}
                    }
                }
            }
            ViewState::Detail => match key.code {
                KeyCode::Char('q') | KeyCode::Esc | KeyCode::Backspace => {
                    self.state = ViewState::List;
                }
                KeyCode::Up => {
                    self.detail_state.scroll_up(1);
                }
                KeyCode::Down => {
                    self.detail_state.scroll_down(1);
                }
                KeyCode::PageUp => {
                    self.detail_state.scroll_up(10);
                }
                KeyCode::PageDown => {
                    self.detail_state.scroll_down(10);
                }
                _ => {}
            },
            ViewState::Create => {
                if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('s') {
                    if let Err(e) = self.create_form.validate() {
                        self.err = Some(e);
                    } else {
                        self.state = ViewState::Creating;
                        self.err = None;
                        self.submit_create(tx);
                    }
                    return;
                }

                match key.code {
                    KeyCode::Esc => {
                        self.state = ViewState::List;
                    }
                    KeyCode::Tab => {
                        self.create_form.next_field();
                    }
                    KeyCode::BackTab => {
                        self.create_form.prev_field();
                    }
                    KeyCode::Char(' ') => {
                        if self.create_form.focus_index == 3 {
                            self.create_form.toggle_public();
                        } else {
                            self.create_form.handle_char(' ');
                        }
                    }
                    KeyCode::Enter => {
                        if self.create_form.focus_index == 3 {
                            if let Err(e) = self.create_form.validate() {
                                self.err = Some(e);
                            } else {
                                self.state = ViewState::Creating;
                                self.err = None;
                                self.submit_create(tx);
                            }
                        } else {
                            self.create_form.handle_enter();
                        }
                    }
                    KeyCode::Backspace => {
                        self.create_form.handle_backspace();
                    }
                    KeyCode::Char(c) => {
                        self.create_form.handle_char(c);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Builds the spinner screen shared by the loading and creating states,
    /// including the status/error footer like the Go version's `footer()`.
    fn spinner_view(&self, message: &str) -> Vec<Line<'static>> {
        let spinner = match self.spinner_frame {
            0 => "⠋",
            1 => "⠙",
            2 => "⠹",
            _ => "⠸",
        };
        let mut lines = vec![
            Line::from(vec![
                Span::styled(spinner, label_style()),
                Span::raw(format!(" {}", message)),
            ]),
            Line::from(""),
        ];
        if let Some(err) = &self.err {
            lines.push(Line::from(Span::styled(
                format!("Error: {}", err),
                error_style(),
            )));
        } else if let Some(status) = &self.status {
            lines.push(Line::from(Span::styled(status.clone(), status_style())));
        }
        lines.push(Line::from(Span::styled(
            "n: new gist · enter: view · r: refresh · /: search · q: quit",
            help_style(),
        )));
        lines
    }

    fn render(&mut self, f: &mut ratatui::Frame) {
        let area = f.area();
        match self.state {
            ViewState::Loading => {
                let p = Paragraph::new(self.spinner_view("Loading gists..."));
                f.render_widget(p, area);
            }
            ViewState::Creating => {
                let p = Paragraph::new(self.spinner_view("Creating gist..."));
                f.render_widget(p, area);
            }
            ViewState::List => {
                render_list_view(
                    f,
                    area,
                    &self.gists,
                    &self.list_state,
                    self.status.as_deref(),
                    self.err.as_deref(),
                );
            }
            ViewState::Detail => {
                if let Some(ref gist) = self.detail_gist {
                    render_detail_view(f, area, gist, &mut self.detail_state, &self.highlighter);
                } else {
                    f.render_widget(Paragraph::new("No gist selected."), area);
                }
            }
            ViewState::Create => {
                render_create_view(f, area, &self.create_form, self.err.as_deref());
            }
        }
    }
}
