use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{Device, SampleFormat, Stream};
use crossbeam_channel::{bounded, Receiver, Sender};
use tracing::{error, info};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::audio::device::find_best_config;

pub struct MicrophoneCapture {
    stream: Option<Stream>,
    receiver: Receiver<Vec<f32>>,
    running: AtomicBool,
    channels: u16,
    sample_rate: u32,
}

impl MicrophoneCapture {
    pub fn new(
        device: &Device,
        sample_rate: u32,
        channels: u16,
    ) -> anyhow::Result<Self> {
        let config = find_best_config(device, sample_rate, channels)
            .ok_or_else(|| anyhow::anyhow!("No supported config for device"))?;

        let (sender, receiver) = bounded::<Vec<f32>>(32);

        let channels = config.channels;
        let actual_sample_rate = config.sample_rate.0;

        let supported_configs: Vec<_> = device.supported_input_configs()
            .map(|configs| configs.collect())
            .unwrap_or_default();
        let sample_format = supported_configs.first()
            .map(|c| c.sample_format())
            .unwrap_or(SampleFormat::F32);

        let stream = build_stream(device, &config, sender.clone(), sample_format)?;

        info!(
            "Microphone capture initialized: {}Hz, {} channels, format: {:?}",
            actual_sample_rate, channels, sample_format
        );

        Ok(Self {
            stream: Some(stream),
            receiver,
            running: AtomicBool::new(false),
            channels,
            sample_rate: actual_sample_rate,
        })
    }

    pub fn start(&mut self) -> anyhow::Result<()> {
        if let Some(stream) = &self.stream {
            stream.play()?;
            self.running.store(true, Ordering::SeqCst);
            info!("Microphone capture started");
        }
        Ok(())
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(stream) = self.stream.take() {
            drop(stream);
        }
        info!("Microphone capture stopped");
    }

    pub fn receive(&self) -> Result<Vec<f32>, crossbeam_channel::RecvError> {
        self.receiver.recv()
    }

    pub fn try_receive(&self) -> Result<Vec<f32>, crossbeam_channel::TryRecvError> {
        self.receiver.try_recv()
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn channels(&self) -> u16 {
        self.channels
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

impl Drop for MicrophoneCapture {
    fn drop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(stream) = self.stream.take() {
            drop(stream);
        }
        info!("Microphone capture dropped");
    }
}

fn convert_to_f32(samples: &[u8], format: SampleFormat, channels: u16) -> Vec<f32> {
    match format {
        SampleFormat::I8 => samples
            .chunks(1)
            .map(|b| (*b.first().unwrap_or(&0) as f32) / 127.0)
            .collect(),
        SampleFormat::I16 => samples
            .chunks(2)
            .map(|chunk| {
                if chunk.len() >= 2 {
                    i16::from_le_bytes([chunk[0], chunk[1]]) as f32 / 32767.0
                } else {
                    0.0
                }
            })
            .collect(),
        SampleFormat::I32 => samples
            .chunks(4)
            .map(|chunk| {
                if chunk.len() >= 4 {
                    i32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as f32 / 2147483647.0
                } else {
                    0.0
                }
            })
            .collect(),
        SampleFormat::U8 => samples
            .chunks(1)
            .map(|b| ((*b.first().unwrap_or(&0) as f32) - 128.0) / 128.0)
            .collect(),
        SampleFormat::U16 => samples
            .chunks(2)
            .map(|chunk| {
                if chunk.len() >= 2 {
                    (u16::from_le_bytes([chunk[0], chunk[1]]) as f32 - 32768.0) / 32768.0
                } else {
                    0.0
                }
            })
            .collect(),
        SampleFormat::U32 => samples
            .chunks(4)
            .map(|chunk| {
                if chunk.len() >= 4 {
                    (u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as f32 - 2147483648.0) / 2147483648.0
                } else {
                    0.0
                }
            })
            .collect(),
        SampleFormat::F32 => samples
            .chunks(4)
            .map(|chunk| {
                if chunk.len() >= 4 {
                    f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])
                } else {
                    0.0
                }
            })
            .collect(),
        SampleFormat::F64 => samples
            .chunks(8)
            .map(|chunk| {
                if chunk.len() >= 8 {
                    f64::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7]]) as f32
                } else {
                    0.0
                }
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn build_stream(
    device: &Device,
    config: &cpal::StreamConfig,
    sender: Sender<Vec<f32>>,
    sample_format: SampleFormat,
) -> anyhow::Result<Stream> {
    let err_fn = |err| error!("Microphone stream error: {}", err);

    let channels = config.channels;

    let stream = match sample_format {
        SampleFormat::I16 => device.build_input_stream(
            config,
            move |data: &[i16], _: &cpal::InputCallbackInfo| {
                let samples: Vec<f32> = data.iter().map(|&s| s as f32 / 32767.0).collect();
                let _ = sender.try_send(samples);
            },
            err_fn,
            None,
        )?,
        SampleFormat::I32 => device.build_input_stream(
            config,
            move |data: &[i32], _: &cpal::InputCallbackInfo| {
                let samples: Vec<f32> = data.iter().map(|&s| s as f32 / 2147483647.0).collect();
                let _ = sender.try_send(samples);
            },
            err_fn,
            None,
        )?,
        SampleFormat::F32 => device.build_input_stream(
            config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let samples: Vec<f32> = data.to_vec();
                let _ = sender.try_send(samples);
            },
            err_fn,
            None,
        )?,
        SampleFormat::F64 => device.build_input_stream(
            config,
            move |data: &[f64], _: &cpal::InputCallbackInfo| {
                let samples: Vec<f32> = data.iter().map(|&s| s as f32).collect();
                let _ = sender.try_send(samples);
            },
            err_fn,
            None,
        )?,
        SampleFormat::U8 => device.build_input_stream(
            config,
            move |data: &[u8], _: &cpal::InputCallbackInfo| {
                let samples: Vec<f32> = data.iter().map(|&s| (s as f32 - 128.0) / 128.0).collect();
                let _ = sender.try_send(samples);
            },
            err_fn,
            None,
        )?,
        _ => {
            return Err(anyhow::anyhow!("Unsupported sample format: {:?}", sample_format));
        }
    };

    Ok(stream)
}
