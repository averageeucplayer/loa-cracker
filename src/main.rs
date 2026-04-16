
#![allow(unused)]

use std::{env, io::{Read, SeekFrom}, path::{Path, PathBuf}};
use clap::Parser;
use log::*;
use flexi_logger::{Duplicate, FileSpec, Logger};
use tokio::fs::{self};
use anyhow::{anyhow, Result};
use crate::{cli::*, compiler::Compiler, config::*, context::PeContext, patcher::*, templates::Templates, types::Address, utils::*};

mod testing;

mod program;
mod patcher;
mod winapi;
mod utils;
mod config;
mod types;
mod context;
mod iter;
mod instr;
mod misc;
mod compiler;
mod predicates;
mod mnemonic;
mod templates;
mod cli;
mod tools;

#[tokio::main]
async fn main() -> Result<()> {
    Logger::try_with_str("debug")?
        // .log_to_file(
        //     FileSpec::default()
        // )
        .duplicate_to_stdout(Duplicate::All)
        .start()?;

    let cli = Cli::parse();
    let exe = std::env::current_exe()?;
    let exec_dir = exe.parent().unwrap();
    let app_path = get_loa_logs_path().ok();

    match cli.command {
        Commands::Run { config_path , backup, dry_run } => {
            let config_path = exec_dir.join(config_path);
            let config: Configuration = Configuration::load(config_path).await?;
            let app_path = resolve_path(&config.app_path.to_string_lossy())?;

            if !app_path.exists() {
                return Err(anyhow!("Could not find app at: {}", app_path.display()));
            }

            if backup {
                info!("Backuping app");
                prepare_backup(&app_path).await?;
            }

            info!("Running config");
            info!("App path: {}", app_path.display());
            info!("Dry run: {}", dry_run);

            let mut patcher: Box<dyn PatcherImpl> = if dry_run {
                Box::new(FakePatcher::new(&app_path).await?)
            } else {
                Box::new(FilePatcher::new(&app_path).await?)
            };
            
            let context = PeContext::new(&app_path).await?;
            let compiler = Compiler::new();
            let program = compiler.compile(config)?;

            program.run(patcher.as_mut(), context).await?;
        },
        Commands::Templates(templates) => {
            match templates {
                TemplatesCommand::List => {
                    println!("Available templates:");
                    println!("  disable-ban-list");
                    println!();
                },
                TemplatesCommand::DisableBanList => {
                    let config_path = exec_dir.join("config.json");
                    let config = Templates::disable_ban_list();
                    info!("Saved template to {}", config_path.display());
                    config.save(config_path).await?;
                },
            }
        },
        Commands::Tool(tool) => {
            match tool {
                ToolCommand::List => {
                    println!("Available tools:");
                    println!("  strings-in-rdata - Extract strings from .rdata section");
                    println!();
                    println!("Usage: loa-cracker tool strings-in-rdata --input <file> [--output <file>] [--min-length <n>] [--utf16]");
                }
                ToolCommand::StringsInRdata { input, output, min_length, utf16 } => {

                    let input: PathBuf = input.or(app_path).expect("No input path provided");

                    tools::dump_strings_from_rdata(&input, output, min_length).await?;
                },
            }
        },
    }
       
    Ok(())
}