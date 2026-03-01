use std::{error::Error, sync::mpsc::Sender};

use ratatui::{
    DefaultTerminal, Frame, crossterm::event::{self, Event, KeyCode, KeyEventKind}, layout::{Alignment, Constraint, Flex, Layout, Rect}, style::{Style, Stylize}, text::Line, widgets::{Block, Clear, List, ListState, Paragraph, Wrap}
};
use walkdir::WalkDir;

use crate::{model::{track::Track, track_store::TrackStore}, music::{self, cmd}, tui::style::get_style};

pub fn run(tx: Sender<music::cmd::Cmd>) -> Result<(), Box<dyn Error>> {
    let terminal = ratatui::init();
    let app_result = App::new(tx).run(terminal);
    ratatui::restore();
    app_result
}

#[derive(PartialEq)]
enum Mode {
    Normal,
    Search
}

struct App {
    tx: Sender<music::cmd::Cmd>,
    track_store: TrackStore,
    files: Vec<Track>,
    files_state: ListState,
    selected: Option<usize>,

    mode: Mode,

    // Display stuff
    file_substr: String
}

impl App {
    fn new(tx: Sender<music::cmd::Cmd>) -> Self {
        App { tx, track_store: TrackStore::new(".".into()), files: vec![], files_state: ListState::default(), selected: None, mode: Mode::Normal, file_substr: String::default() }
    }

    fn run(mut self, mut terminal: DefaultTerminal) -> Result<(), Box<dyn Error>> {
        self.files_state = ListState::default().with_selected(Some(0));
        loop {
            terminal.draw(|frame| self.draw(frame))?;

            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match self.mode {
                        Mode::Search => {
                            match key.code {
                                KeyCode::Char(char) => self.file_substr.push(char),
                                KeyCode::Tab => self.mode = Mode::Normal,
                                KeyCode::Backspace => { self.file_substr.pop(); },
                                _ => {}
                            }
                        }
                        Mode::Normal => {
                            match key.code {
                                KeyCode::Char('q') => {
                                    self.tx.send(cmd::Cmd::Quit)?;
                                    return Ok(())
                                },
                                KeyCode::Tab => {
                                    self.file_substr = String::default();
                                    self.mode = Mode::Search
                                },
                                KeyCode::Char('j') => self.files_state.select_next(),
                                KeyCode::Char('k') => self.files_state.select_previous(),
                                KeyCode::Char('a') => {
                                    self.selected = self.files_state.selected();
                                    if let Some(idx) = self.selected {
                                        let x = self.files.get(idx).unwrap();
                                        self.tx.send(cmd::Cmd::Enqueue(x.path.clone())).expect("Failed to send!");
                                    }
                                },
                                KeyCode::Char(' ') => { self.tx.send(cmd::Cmd::TogglePause).expect("Failed to send!"); },
                                KeyCode::Enter => {
                                    self.selected = self.files_state.selected();
                                    if let Some(idx) = self.selected {
                                        let x = self.files.get(idx).unwrap();
                                        self.tx.send(cmd::Cmd::Start(x.path.clone())).expect("Failed to send!");
                                    }
                                },
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }

    fn draw(&mut self, frame: &mut Frame) {
        let area = frame.area();

        let vertical = Layout::vertical([Constraint::Max(3), Constraint::Max(3), Constraint::Min(5)]);
        let [instructions, filter, content] = vertical.areas(area);

        let text = if let Some(idx) = self.selected {
            if let Some(selection) = self.files.get(idx) {
                Line::from(selection.to_string())
            } else {
                Line::from("Impossible selection".to_string())
            }
        } else {
                Line::from("No selection...")
        };
        let paragraph = Paragraph::new(text)
            .centered()
            .wrap(Wrap { trim: true });
        frame.render_widget(paragraph, instructions);

        let filter_text = Line::from(self.file_substr.clone());
        let filter_paragraph = Paragraph::new(filter_text).wrap(Wrap { trim: true}).block(Block::bordered().title("Search")).style(get_style(self.mode == Mode::Search));
        frame.render_widget(filter_paragraph, filter);

        let list = List::new(self.files.iter().filter_map(|f| {
            let s = match &f.name
            {
                Some(p) => p.to_string(),
                None => f.path.to_string_lossy().to_string()
            };
            if s.contains(&self.file_substr) {
                Some(f.to_string())
            } else {
                None
            }
        }))
        .block(Block::bordered().title("Songs"))
        .style(get_style(self.mode == Mode::Normal))
        .highlight_style(Style::new().italic().bg(ratatui::style::Color::Red))
        .highlight_symbol(">>")
        .direction(ratatui::widgets::ListDirection::TopToBottom);

        frame.render_stateful_widget(list, content, &mut self.files_state);
    }
}