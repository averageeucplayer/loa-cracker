use std::{env, path::{Path, PathBuf}};
use anyhow::{anyhow, Result};
use iced_x86::{Formatter, NasmFormatter};
use tokio::fs;
use log::*;
use regex::Regex;

pub fn resolve_path(path: &str) -> Result<PathBuf> {
    let re = Regex::new(r"%([^%]+)%").unwrap();
    let mut resolved = path.to_string();
    
    for cap in re.captures_iter(path) {
        let var_name = &cap[1];
        let var_value = std::env::var(var_name)
            .map_err(|_| anyhow!("Environment variable '{}' not found", var_name))?;
        resolved = resolved.replace(&format!("%{}%", var_name), &var_value);
    }
    
    Ok(PathBuf::from(resolved))
}

pub fn parse_replace_bytes(s: &str) -> Result<Vec<u8>> {

    if s.starts_with('"') && s.ends_with('"') {
        let inner = &s[1..s.len()-1];
        Ok(inner.as_bytes().to_vec())
    } else if s.starts_with("0x") {

        let hex = &s[2..];
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i+2], 16))
            .collect::<Result<Vec<u8>, _>>()
            .map_err(|e| anyhow!("Invalid hex: {}", e))
    } else {
        // Treat as literal string
        Ok(s.as_bytes().to_vec())
    }
}

pub async fn prepare_backup(path: &Path) -> Result<()> {
    let backup_path: PathBuf = {
        let mut path = path.to_path_buf();
        let mut os_string = path
            .file_name()
            .unwrap()
            .to_os_string();

        os_string.push(".bak");
        path.set_file_name(os_string);
        path
    };

    info!("Backuping app to {backup_path:?}");
    fs::copy(&path, &backup_path).await?;

    Ok(())
}

pub fn configure_formatter(formatter: &mut NasmFormatter) {
    let options = formatter.options_mut();
    options.set_rip_relative_addresses(true);
    options.set_hex_prefix("0x");
    options.set_hex_suffix("");
    options.set_uppercase_hex(false);
    options.set_leading_zeros(false);
    options.set_branch_leading_zeros(false);
}

pub fn get_loa_logs_path() -> Result<PathBuf> {
    let file_name = "LOA Logs.exe";
    let local_app_data = env::var("LOCALAPPDATA")?;
    let file_path = PathBuf::from(local_app_data).join("LOA Logs").join(file_name);
    Ok(file_path)
}

pub fn extract_strings(bytes: &[u8], min_len: usize) -> Vec<(usize, String)> {
    let mut strings = Vec::new();
    let mut current = Vec::new();
    let mut start_offset = 0;
    
    for (i, &b) in bytes.iter().enumerate() {
        if b.is_ascii_graphic() || b == b' ' || b == b'\t' {
            if current.is_empty() {
                start_offset = i;
            }
            current.push(b);
        } else {
            if current.len() >= min_len {
                if let Ok(s) = String::from_utf8(current.clone()) {
                    strings.push((start_offset, s));
                }
            }
            current.clear();
        }
    }
    
    if current.len() >= min_len {
        if let Ok(s) = String::from_utf8(current) {
            strings.push((start_offset, s));
        }
    }
    
    strings
}