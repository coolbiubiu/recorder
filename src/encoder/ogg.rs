use std::path::Path;
use crate::encoder::AudioEncoder;

pub struct OggEncoder {
    bytes_written: u64,
}

impl OggEncoder {
    pub fn new<P: AsRef<Path>>(_path: P, _sample_rate: u32, _channels: u16) -> anyhow::Result<Self> {
        Ok(Self {
            bytes_written: 0,
        })
    }
}

impl AudioEncoder for OggEncoder {
    fn write_samples(&mut self, samples: &[f32]) -> anyhow::Result<usize> {
        let bytes = samples.len() * 2;
        self.bytes_written += bytes as u64;
        Ok(bytes)
    }

    fn finish(&mut self) -> anyhow::Result<()> {
        Ok(())
    }
}
