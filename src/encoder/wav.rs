use std::path::Path;
use hound::{WavWriter, WavSpec, SampleFormat};
use crate::encoder::AudioEncoder;

pub struct WavEncoder {
    writer: Option<WavWriter<std::io::BufWriter<std::fs::File>>>,
    bytes_written: u64,
}

impl WavEncoder {
    pub fn new<P: AsRef<Path>>(path: P, sample_rate: u32, channels: u16) -> anyhow::Result<Self> {
        let spec = WavSpec {
            channels,
            sample_rate,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        let writer = WavWriter::create(path, spec)?;
        Ok(Self {
            writer: Some(writer),
            bytes_written: 0,
        })
    }
}

impl AudioEncoder for WavEncoder {
    fn write_samples(&mut self, samples: &[f32]) -> anyhow::Result<usize> {
        if let Some(writer) = &mut self.writer {
            for &sample in samples {
                let scaled = (sample * 32767.0).clamp(-32768.0, 32767.0) as i16;
                writer.write_sample(scaled)?;
            }
            let bytes = samples.len() * 2;
            self.bytes_written += bytes as u64;
            Ok(bytes)
        } else {
            Ok(0)
        }
    }

    fn finish(&mut self) -> anyhow::Result<()> {
        if let Some(writer) = self.writer.take() {
            writer.finalize()?;
        }
        Ok(())
    }
}
