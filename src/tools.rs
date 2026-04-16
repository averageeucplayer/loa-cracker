use std::path::PathBuf;
use crate::{context::PeContext, utils::extract_strings};
use anyhow::{anyhow, Result};

pub async fn dump_strings_from_rdata(path: &PathBuf, output: Option<PathBuf>, min_length: usize) -> Result<()> {
    let context = PeContext::new(&path).await?;
    let rdata = context.rdata().ok_or_else(|| anyhow!("rdata missing"))?;
    let strings = extract_strings(&rdata.bytes, 4);

    let mut writer: Box<dyn std::io::Write> = if let Some(output_path) = output {
        Box::new(std::fs::File::create(output_path)?)
    } else {
        Box::new(std::io::stdout())
    };
        
    for (offset, string) in strings {
        let va = rdata.start_va.0 + offset as u64;
        let file_offset = rdata.pointer_to_raw_data + offset as u64;
        writeln!(writer, "[VA: 0x{:08X}] [FO: 0x{:08X}] \"{}\"", va, file_offset, string)?;
    }

    Ok(())
}