use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

pub enum FileType {
    Image,
    Text,
    Directory,
}

#[derive(Clone, Default)]
pub struct FileMetadata {
    pub size: u64,
    pub modified: Option<SystemTime>,
}

impl FileType {
    pub fn from_path(path: &Path) -> Self {
        if path.is_dir() {
            return Self::Directory;
        }
        match path.extension().and_then(|e| e.to_str()) {
            Some(ext) => match ext.to_lowercase().as_str() {
                "avif" | "bmp" | "dds" | "exr" | "ff" | "gif" | "hdr" | "ico" | "jpeg" | "jpg"
                | "png" | "pnm" | "qoi" | "tga" | "tiff" | "webp" => Self::Image,
                _ => Self::Text,
            },
            None => Self::Text,
        }
    }
}

#[derive(Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub is_dir: bool,
    pub metadata: FileMetadata,
}

impl FileEntry {
    pub fn display_name(&self) -> String {
        let name = self.path.file_name().unwrap_or_default().to_string_lossy();
        if self.is_dir {
            format!("{}/", name)
        } else {
            name.to_string()
        }
    }
}

pub fn read_dir(path: &Path) -> Vec<FileEntry> {
    let mut files: Vec<FileEntry> = fs::read_dir(path)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| {
                    let meta = e.metadata().ok();
                    FileEntry {
                        path: e.path(),
                        is_dir: e.path().is_dir(),
                        metadata: FileMetadata {
                            size: meta.as_ref().map(|m| m.len()).unwrap_or(0),
                            modified: meta.and_then(|m| m.modified().ok()),
                        },
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.path.cmp(&b.path)));
    files
}
