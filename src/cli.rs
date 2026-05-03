use std::path::PathBuf;

#[derive(clap::Parser)]
pub struct Cli {
    #[arg(short, long, default_value_t = false)]
    pub verbose: bool,

    #[arg(short, long)]
    pub java_cmd: Option<String>,

    pub server_path: Option<PathBuf>,
}
