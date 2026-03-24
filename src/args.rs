use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(author, version)]
pub struct Args {
    /// The directory to start in
    pub path: Option<PathBuf>,

    /// Milliseconds to wait before loading a preview
    #[arg(short, long, default_value_t = 150)]
    pub debounce: u64,

    /// Maximum characters to load for text previews
    #[arg(short, long, default_value_t = 4000)]
    pub limit: usize,
}
