use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, Stream, SupportedStreamConfigRange};
use crossbeam_channel::{bounded, Receiver, Sender};
use tracing::{error, info, warn};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct SystemAudioCapture {
    stream: Option<Stream>,
    receiver: Receiver<Vec<f32>>,
    running: AtomicBool,
    channels: u16,
    sample_rate: u32,
}

fn get_pulse_monitor_device() -> Option<(Device, cpal::StreamConfig)> {
    let host = cpal::default_host();

    let devices = match host.input_devices() {
        Ok(d) => d,
        Err(e) => {
            warn!("Failed to get input devices for monitor search: {}", e);
            return None;
        }
    };

    for device in devices {
        let name = device.name().unwrap_or_default();
        if name.contains("monitor") {
            if let Ok(configs) = device.supported_input_configs() {
                let configs: Vec<SupportedStreamConfigRange> = configs.collect();
                if let Some(config) = configs.iter().find(|c| {
                    c.channels() == 2 && c.min_sample_rate().0 <= 48000 && c.max_sample_rate().0 >= 48000
                }) {
                    let stream_config = cpal::StreamConfig {
                        sample_rate: cpal::SampleRate(48000),
                        channels: 2,
                        buffer_size: cpal::BufferSize::Default,
                    };
                    info!("Found PulseAudio monitor: {} @ 48kHz", name);
                    return Some((device, stream_config));
                }
                if let Some(config) = configs.first() {
                    let stream_config = cpal::StreamConfig {
                        sample_rate: config.max_sample_rate(),
                        channels: config.channels().min(2),
                        buffer_size: cpal::BufferSize::Default,
                    };
                    info!("Found PulseAudio monitor: {} @ {}kHz", name, config.max_sample_rate().0 / 1000);
                    return Some((device, stream_config));
                }
            }
        }
    }

    warn!("No PulseAudio monitor device found");
    None
}

impl SystemAudioCapture {
    pub fn new(
        device: &Device,
        sample_rate: u32,
        channels: u16,
    ) -> anyhow::Result<Self> {
        let (device, config) = get_pulse_monitor_device()
            .unwrap_or_else(|| {
                let config = cpal::StreamConfig {
                    sample_rate: cpal::SampleRate(sample_rate),
                    channels,
                    buffer_size: cpal::BufferSize::Default,
                };
                (device.clone(), config)
            });

        let (sender, receiver) = bounded::<Vec<f32>>(32);

        let actual_channels = config.channels;
        let actual_sample_rate = config.sample_rate.0;

        let stream = build_stream(&device, &config, sender.clone())?;

        info!(
            "System audio capture initialized: {}Hz, {} channels",
            actual_sample_rate, actual_channels
        );

        Ok(Self {
            stream: Some(stream),
            receiver,
            running: AtomicBool::new(false),
            channels: actual_channels,
            sample_rate: actual_sample_rate,
        })
    }

    pub fn start(&mut self) -> anyhow::Result<()> {
        if let Some(stream) = &self.stream {
            stream.play()?;
            self.running.store(true, Ordering::SeqCst);
            info!("System audio capture started");
        }
        Ok(())
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(stream) = self.stream.take() {
            drop(stream);
        }
        info!("System audio capture stopped");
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

impl Drop for SystemAudioCapture {
    fn drop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(stream) = self.stream.take() {
            drop(stream);
        }
        info!("System audio capture dropped");
    }
}

fn build_stream(
    device: &Device,
    config: &cpal::StreamConfig,
    sender: Sender<Vec<f32>>,
) -> anyhow::Result<Stream> {
    let err_fn = |err| error!("System audio stream error: {}", err);

    let stream = device.build_input_stream(
        config,
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            let samples: Vec<f32> = data.to_vec();
            let _ = sender.try_send(samples);
        },
        err_fn,
        None,
    )?;

    Ok(stream)
}
