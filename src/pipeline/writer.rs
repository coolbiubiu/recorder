use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub struct FileWriter {
    writer: BufWriter<File>,
    bytes_written: u64,
}

impl FileWriter {
    pub fn new<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let file = File::create(path)?;
        let writer = BufWriter::new(file);
        Ok(Self {
            writer,
            bytes_written: 0,
        })
    }

    pub fn write(&mut self, data: &[u8]) -> anyhow::Result<usize> {
        self.writer.write_all(data)?;
        let len = data.len();
        self.bytes_written += len as u64;
        Ok(len)
    }

    pub fn flush(&mut self) -> anyhow::Result<()> {
        self.writer.flush()?;
        Ok(())
    }

    pub fn finish(&mut self) -> anyhow::Result<()> {
        self.writer.flush()?;
        Ok(())
    }

    pub fn bytes_written(&self) -> u64 {
        self.bytes_written
    }
}
