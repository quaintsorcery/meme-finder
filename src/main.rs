use std::path::PathBuf;

use clap::Parser;
use color_eyre::eyre::Result;
use mf::{app::App, args::Args};
use ratatui_image::picker::Picker;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    let args = Args::parse();

    let picker = Picker::from_query_stdio()?;

    let path = match &args.path {
        Some(p) => p.clone(),
        None => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };

    let app = App::new(path, picker, args.clone());
    let terminal = ratatui::init();

    let run_result = app.run(terminal).await;

    ratatui::restore();

    match run_result {
        Ok(final_path) => {
            println!("{}", final_path.display());
            Ok(())
        }
        Err(e) => Err(e),
    }
}
