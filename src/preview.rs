use std::{path::PathBuf, sync::Arc, time::Duration};

use ratatui_image::{
    picker::Picker,
    thread::{ResizeRequest, ThreadProtocol},
};
use tokio::{
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    task::JoinHandle,
};
use tokio_util::sync::CancellationToken;

use crate::{
    app::AppEvent,
    args::Args,
    file_system::{FileEntry, FileType, read_dir},
};

pub enum PreviewContent {
    None,
    Loading,
    Directory(Vec<FileEntry>),
    Text(String),
    Image(ThreadProtocol),
    Error(String),
}

pub struct Preview {
    pub picker: Arc<Picker>,
    pub content: PreviewContent,
    current_task: Option<(JoinHandle<()>, CancellationToken)>,
    pub resize_tx: UnboundedSender<ResizeRequest>,
    pub resize_rx: UnboundedReceiver<ResizeRequest>,
    pub config: Args,
}

impl Preview {
    pub fn new(picker: Picker, config: Args) -> Self {
        let (resize_tx, resize_rx) = unbounded_channel();
        Self {
            picker: Arc::new(picker),
            content: PreviewContent::None,
            current_task: None,
            resize_tx,
            resize_rx,
            config,
        }
    }

    pub fn cancel(&mut self) {
        if let Some((handle, token)) = self.current_task.take() {
            token.cancel();
            handle.abort();
        }
    }

    pub fn load(&mut self, path: PathBuf, event_tx: UnboundedSender<AppEvent>) {
        self.cancel();
        match FileType::from_path(&path) {
            FileType::Directory => self.content = PreviewContent::Directory(read_dir(&path)),
            FileType::Image => {
                self.content = PreviewContent::Loading;
                self.current_task = Some(self.spawn_image_loader(path, event_tx));
            }
            FileType::Text => {
                self.content = PreviewContent::Loading;
                self.current_task = Some(self.spawn_text_loader(path, event_tx));
            }
        }
    }

    fn spawn_text_loader(
        &self,
        path: PathBuf,
        tx: UnboundedSender<AppEvent>,
    ) -> (JoinHandle<()>, CancellationToken) {
        let token = CancellationToken::new();
        let cancel = token.clone();
        let limit = self.config.limit;
        let delay = Duration::from_millis(self.config.debounce);

        let handle = tokio::spawn(async move {
            tokio::time::sleep(delay).await;
            if cancel.is_cancelled() {
                return;
            }
            let content = match tokio::fs::read_to_string(&path).await {
                Ok(s) => PreviewContent::Text(s.chars().take(limit).collect()),
                Err(e) => PreviewContent::Error(e.to_string()),
            };
            let _ = tx.send(AppEvent::PreviewReady(content));
        });
        (handle, token)
    }

    fn spawn_image_loader(
        &self,
        path: PathBuf,
        tx: UnboundedSender<AppEvent>,
    ) -> (JoinHandle<()>, CancellationToken) {
        let token = CancellationToken::new();
        let cancel = token.clone();
        let picker = self.picker.clone();
        let resize_tx = self.resize_tx.clone();
        let delay = Duration::from_millis(self.config.debounce);

        let handle = tokio::task::spawn_blocking(move || {
            std::thread::sleep(delay);
            if cancel.is_cancelled() {
                return;
            }

            let result = image::ImageReader::open(path)
                .map_err(|e| e.to_string())
                .and_then(|r| r.decode().map_err(|e| e.to_string()));

            match result {
                Ok(img) => {
                    let protocol = picker.new_resize_protocol(img);
                    let content =
                        PreviewContent::Image(ThreadProtocol::new(resize_tx, Some(protocol)));
                    let _ = tx.send(AppEvent::PreviewReady(content));
                }
                Err(e) => {
                    let _ = tx.send(AppEvent::PreviewReady(PreviewContent::Error(e)));
                }
            }
        });
        (handle, token)
    }
}
