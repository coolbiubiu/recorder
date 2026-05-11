use std::path::Path;
use flac_encoder::FlacBuilder;
use crate::encoder::AudioEncoder;

pub struct FlacEncoder {
    samples: Vec<f32>,
    sample_rate: u32,
    channels: u16,
    path: std::path::PathBuf,
    bytes_written: u64,
}

impl FlacEncoder {
    pub fn new<P: AsRef<Path>>(path: P, sample_rate: u32, channels: u16) -> anyhow::Result<Self> {
        Ok(Self {
            samples: Vec::new(),
            sample_rate,
            channels,
            path: path.as_ref().to_path_buf(),
            bytes_written: 0,
        })
    }
}

impl AudioEncoder for FlacEncoder {
    fn write_samples(&mut self, samples: &[f32]) -> anyhow::Result<usize> {
        self.samples.extend_from_slice(samples);
        let bytes = samples.len() * 2;
        self.bytes_written += bytes as u64;
        Ok(bytes)
    }

    fn finish(&mut self) -> anyhow::Result<()> {
        let channels = self.channels as usize;
        let mut planar = vec![Vec::with_capacity(self.samples.len() / channels); channels];
        for (i, &sample) in self.samples.iter().enumerate() {
            planar[i % channels].push(sample);
        }
        let builder = FlacBuilder::from_planar(&planar, self.sample_rate)
            .compression_level(5);
        builder.write_file(&self.path).map_err(|e| anyhow::anyhow!("FLAC encode error: {:?}", e))?;
        Ok(())
    }
}
