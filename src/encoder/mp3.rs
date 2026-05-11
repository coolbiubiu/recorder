use std::path::Path;
use lame::Lame;
use crate::encoder::AudioEncoder;

pub struct Mp3Encoder {
    encoder: Option<Lame>,
    file: std::fs::File,
    bytes_written: u64,
}

unsafe impl Send for Mp3Encoder {}

impl Mp3Encoder {
    pub fn new<P: AsRef<Path>>(path: P, sample_rate: u32, channels: u16) -> anyhow::Result<Self> {
        let mut encoder = Lame::new().ok_or_else(|| anyhow::anyhow!("Failed to create LAME encoder"))?;
        encoder.set_sample_rate(sample_rate).map_err(|e| anyhow::anyhow!("LAME error: {:?}", e))?;
        encoder.set_channels(channels as u8).map_err(|e| anyhow::anyhow!("LAME error: {:?}", e))?;
        encoder.set_quality(2).map_err(|e| anyhow::anyhow!("LAME error: {:?}", e))?;
        encoder.init_params().map_err(|e| anyhow::anyhow!("LAME error: {:?}", e))?;
        let file = std::fs::File::create(path)?;
        Ok(Self {
            encoder: Some(encoder),
            file,
            bytes_written: 0,
        })
    }
}

impl AudioEncoder for Mp3Encoder {
    fn write_samples(&mut self, samples: &[f32]) -> anyhow::Result<usize> {
        if let Some(encoder) = &mut self.encoder {
            let int_samples: Vec<i16> = samples.iter()
                .map(|&s| (s * 32767.0).clamp(-32768.0, 32767.0) as i16)
                .collect();
            let mut mp3_buf = vec![0u8; 8192];
            let num_samples = int_samples.len() / 2;
            let left: Vec<i16> = int_samples.iter().step_by(2).copied().collect();
            let right: Vec<i16> = int_samples.iter().skip(1).step_by(2).copied().collect();
            if !left.is_empty() && !right.is_empty() {
                let mp3_bytes = encoder.encode(&left[..num_samples.min(left.len())], &right[..num_samples.min(right.len())], &mut mp3_buf)
                    .map_err(|e| anyhow::anyhow!("LAME encode error: {:?}", e))?;
                if mp3_bytes > 0 {
                    use std::io::Write;
                    self.file.write_all(&mp3_buf[..mp3_bytes])?;
                }
            }
            let bytes = samples.len() * 2;
            self.bytes_written += bytes as u64;
            Ok(bytes)
        } else {
            Ok(0)
        }
    }

    fn finish(&mut self) -> anyhow::Result<()> {
        if let Some(mut encoder) = self.encoder.take() {
            let mut mp3_buf = vec![0u8; 8192];
            let left: Vec<i16> = vec![0; 1];
            let right: Vec<i16> = vec![0; 1];
            for _ in 0..8 {
                let _ = encoder.encode(&left, &right, &mut mp3_buf);
            }
        }
        Ok(())
    }
}
