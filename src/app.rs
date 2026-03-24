use std::path::PathBuf;

use color_eyre::eyre::Result;
use crossterm::event::{Event, EventStream, KeyCode};
use futures::{FutureExt, StreamExt};
use ratatui::{DefaultTerminal, widgets::*};
use tokio::select;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::{
    args::Args,
    file_system::{FileEntry, read_dir},
    preview::{Preview, PreviewContent},
    ui,
};

pub enum AppEvent {
    FileChanged,
    PreviewReady(PreviewContent),
}

pub struct App {
    pub running: bool,
    pub current_dir: PathBuf,
    pub files: Vec<FileEntry>,
    pub list_state: ListState,
    pub preview: Preview,
    event_tx: UnboundedSender<AppEvent>,
    event_rx: UnboundedReceiver<AppEvent>,
}

impl App {
    pub fn new(dir: PathBuf, picker: ratatui_image::picker::Picker, args: Args) -> Self {
        let (event_tx, event_rx) = unbounded_channel();
        Self {
            running: true,
            current_dir: dir,
            files: Vec::new(),
            list_state: ListState::default(),
            preview: Preview::new(picker, args),
            event_tx,
            event_rx,
        }
    }

    pub async fn run(mut self, mut terminal: DefaultTerminal) -> Result<PathBuf> {
        self.refresh_files();
        self.update_preview();
        let mut events = EventStream::new();

        while self.running {
            terminal.draw(|f| ui::render(&mut self, f))?;

            select! {
                maybe_event = events.next().fuse() => {
                    if let Some(Ok(Event::Key(key))) = maybe_event {
                        self.handle_key(key.code);
                    }
                }
                maybe_app_event = self.event_rx.recv() => {
                    if let Some(event) = maybe_app_event {
                        self.handle_app_event(event);
                    }
                }
                maybe_resize = self.preview.resize_rx.recv() => {
                    if let Some(req) = maybe_resize {
                        if let PreviewContent::Image(ref mut protocol) = self.preview.content {
                            protocol.update_resized_protocol(req.resize_encode()?);
                        }
                    }
                }
            }
        }
        Ok(self.current_dir)
    }

    fn handle_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Left | KeyCode::Char('h') | KeyCode::Backspace => self.go_back(),
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Enter => self.enter_dir(),
            KeyCode::Home | KeyCode::Char('g') => self.list_state.select(Some(0)),
            KeyCode::End | KeyCode::Char('G') => self
                .list_state
                .select(Some(self.files.len().saturating_sub(1))),
            KeyCode::PageUp => self.move_selection(-10),
            KeyCode::PageDown => self.move_selection(10),
            _ => {}
        }
        self.update_preview();
    }

    fn move_selection(&mut self, delta: i32) {
        if self.files.is_empty() {
            return;
        }
        let i = self.list_state.selected().unwrap_or(0) as i32;
        let new_i = (i + delta).clamp(0, self.files.len() as i32 - 1) as usize;
        self.list_state.select(Some(new_i));
    }

    fn enter_dir(&mut self) {
        if let Some(i) = self.list_state.selected() {
            let entry = self.files[i].clone();
            if entry.is_dir {
                self.current_dir = entry.path;
                self.refresh_files();
            }
        }
    }

    fn go_back(&mut self) {
        if let Some(parent) = self.current_dir.parent() {
            let old_dir = self.current_dir.clone();
            self.current_dir = parent.to_path_buf();
            self.refresh_files();
            if let Some(idx) = self.files.iter().position(|f| f.path == old_dir) {
                self.list_state.select(Some(idx));
            }
        }
    }

    fn refresh_files(&mut self) {
        self.files = read_dir(&self.current_dir);
        if !self.files.is_empty() {
            self.list_state.select(Some(0));
        }
    }

    fn update_preview(&mut self) {
        if let Some(i) = self.list_state.selected() {
            if let Some(entry) = self.files.get(i) {
                self.preview.load(entry.path.clone(), self.event_tx.clone());
            }
        }
    }

    fn handle_app_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::PreviewReady(content) => self.preview.content = content,
            AppEvent::FileChanged => self.refresh_files(),
        }
    }
}
