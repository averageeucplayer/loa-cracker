use std::{io::SeekFrom, path::Path};
use async_trait::async_trait;
use log::*;
use tokio::{fs::{File, OpenOptions}, io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt}};
use anyhow::Result;

pub struct FilePatcher(File);

#[async_trait]
pub trait PatcherImpl {
    async fn patch(&mut self, file_offset: u64, buffer: &[u8]) -> Result<()>;
}

impl FilePatcher {
    pub async fn new(path: &Path) -> Result<Self> {
        let file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .await?;

        Ok(Self(file))
    }
}

#[async_trait]
impl PatcherImpl for FilePatcher {

    async fn patch(&mut self, file_offset: u64, buffer: &[u8]) -> Result<()> {

        self.0.seek(SeekFrom::Start(file_offset)).await?;
        self.0.write_all(buffer).await?;
        
        Ok(())
    }
}

pub struct FakePatcher(File);

impl FakePatcher {
    pub async fn new(path: &Path) -> Result<Self> {
        let file: File = OpenOptions::new()
            .read(true)
            .write(false)
            .open(path)
            .await?;

        Ok(Self(file))
    }
}

#[async_trait]
impl PatcherImpl for FakePatcher {

    async fn patch(&mut self, file_offset: u64, buffer: &[u8]) -> Result<()> {

        self.0.seek(SeekFrom::Start(file_offset)).await?;
        let mut read_buffer = vec![0; buffer.len()];
        self.0.read(&mut read_buffer).await?;
        debug!("Would overwrite {} with {}", hex::encode(read_buffer), hex::encode(buffer));

        Ok(())
    }
}
