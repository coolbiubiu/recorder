pub mod wav;
pub mod flac;
pub mod mp3;
pub mod ogg;

use std::path::Path;

pub trait AudioEncoder {
    fn write_samples(&mut self, samples: &[f32]) -> anyhow::Result<usize>;
    fn finish(&mut self) -> anyhow::Result<()>;
}

pub fn create_encoder(
    format: crate::config::AudioFormat,
    sample_rate: u32,
    channels: u16,
    path: &Path,
) -> anyhow::Result<Box<dyn AudioEncoder + Send>> {
    match format {
        crate::config::AudioFormat::Wav => {
            Ok(Box::new(wav::WavEncoder::new(path, sample_rate, channels)?))
        }
        crate::config::AudioFormat::Flac => {
            Ok(Box::new(flac::FlacEncoder::new(path, sample_rate, channels)?))
        }
        crate::config::AudioFormat::Mp3 => {
            Ok(Box::new(mp3::Mp3Encoder::new(path, sample_rate, channels)?))
        }
        crate::config::AudioFormat::Ogg => {
            Ok(Box::new(ogg::OggEncoder::new(path, sample_rate, channels)?))
        }
    }
}
