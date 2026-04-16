use std::path::PathBuf;
use clap::{Parser, Subcommand};
use anyhow::Result;
use log::info;

#[derive(Parser)]
#[command(name = "loa-cracker")]
#[command(about = "Binary analysis and patching tool", long_about = None)]
#[command(version)] 
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short, long, default_value = "info")]
    log_level: String,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Execute actions from a config file
    Run {
        #[arg(short, long, default_value = "config.json")]
        config_path: PathBuf,
        
        #[arg(short, long, default_value_t = true)]
        backup: bool,

        #[arg(short, long, default_value_t = false)]
        dry_run: bool,
    },
    
    /// Available templates to use
    #[command(subcommand)]
    Templates(TemplatesCommand),
    
    /// Runs tools
    #[command(subcommand)]
    Tool(ToolCommand),
}

#[derive(Subcommand)]
pub enum TemplatesCommand {
    /// Available templates
    List,
    /// Disables ban list
    DisableBanList
}

#[derive(Subcommand)]
pub enum ToolCommand {
    List,
    StringsInRdata {

        #[arg(short, long, default_value = None)]
        input: Option<PathBuf>,

        #[arg(short, long, default_value = "rdata_dump.txt")]
        output: Option<PathBuf>,
        
        #[arg(short, long, default_value = "4")]
        min_length: usize,
        
        /// Use UTF-16 encoding (default is ASCII)
        #[arg(long)]
        utf16: bool,
    },
}
