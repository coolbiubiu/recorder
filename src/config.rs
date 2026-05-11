use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub sample_rate: u32,
    pub channels: u16,
    pub bit_depth: u16,
    pub output_format: AudioFormat,
    pub save_directory: Option<PathBuf>,
    pub microphone_volume: f32,
    pub system_volume: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioFormat {
    Wav,
    Flac,
    Mp3,
    Ogg,
}

impl AudioFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            AudioFormat::Wav => "wav",
            AudioFormat::Flac => "flac",
            AudioFormat::Mp3 => "mp3",
            AudioFormat::Ogg => "ogg",
        }
    }

    pub fn all() -> &'static [AudioFormat] {
        &[AudioFormat::Wav, AudioFormat::Flac, AudioFormat::Mp3, AudioFormat::Ogg]
    }

    pub fn name(&self) -> &'static str {
        match self {
            AudioFormat::Wav => "WAV",
            AudioFormat::Flac => "FLAC",
            AudioFormat::Mp3 => "MP3",
            AudioFormat::Ogg => "OGG",
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            sample_rate: 48000,
            channels: 2,
            bit_depth: 16,
            output_format: AudioFormat::Flac,
            save_directory: None,
            microphone_volume: 1.0,
            system_volume: 1.0,
        }
    }
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let config_path = Self::config_path();
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let config: Config = ron::from_str(&content)?;
            Ok(config)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let config_path = Self::config_path();
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default())?;
        std::fs::write(&config_path, content)?;
        Ok(())
    }

    fn config_path() -> PathBuf {
        let mut path = Self::app_dir();
        path.push("config.ron");
        path
    }

    pub fn app_dir() -> PathBuf {
        let mut path = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push(".literecord");
        path
    }

    pub fn save_directory(&self) -> PathBuf {
        self.save_directory.clone().unwrap_or_else(|| {
            let mut path = Self::app_dir();
            path.push("recordings");
            path
        })
    }
}
