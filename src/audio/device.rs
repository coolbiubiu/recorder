use cpal::traits::{DeviceTrait, HostTrait};
use cpal::{Device, Host, SupportedStreamConfigRange};
use tracing::{info, warn};

pub fn get_host() -> Host {
    cpal::default_host()
}

pub fn list_input_devices() -> Vec<Device> {
    let host = get_host();
    match host.input_devices() {
        Ok(devices) => devices.collect(),
        Err(e) => {
            warn!("Failed to list input devices: {}", e);
            Vec::new()
        }
    }
}

pub fn list_output_devices() -> Vec<Device> {
    let host = get_host();
    match host.output_devices() {
        Ok(devices) => devices.collect(),
        Err(e) => {
            warn!("Failed to list output devices: {}", e);
            Vec::new()
        }
    }
}

pub fn get_default_input_device() -> Option<Device> {
    let host = get_host();
    host.default_input_device()
        .filter(|d| {
            let name = d.name().unwrap_or_default();
            !name.contains("monitor")
        })
        .or_else(|| {
            warn!("Default input device not found or is monitor, trying first available device");
            list_input_devices().into_iter().find(|d| {
                let name = d.name().unwrap_or_default();
                !name.contains("monitor")
            })
        })
}

pub fn get_default_output_device() -> Option<Device> {
    let host = get_host();
    host.default_output_device().or_else(|| {
        warn!("Default output device not found, trying first available device");
        list_output_devices().into_iter().next()
    })
}

pub fn device_name(device: &Device) -> String {
    device.name().unwrap_or_else(|_| "Unknown Device".to_string())
}

pub fn get_supported_configs(device: &Device) -> Vec<SupportedStreamConfigRange> {
    match device.supported_input_configs() {
        Ok(configs) => configs.collect(),
        Err(e) => {
            warn!("Failed to get supported configs: {}", e);
            Vec::new()
        }
    }
}

pub fn find_best_config(
    device: &Device,
    target_sample_rate: u32,
    target_channels: u16,
) -> Option<cpal::StreamConfig> {
    let configs = get_supported_configs(device);

    let exact = configs.iter().find(|c| {
        c.min_sample_rate().0 <= target_sample_rate
            && target_sample_rate <= c.max_sample_rate().0
            && c.channels() == target_channels
    });

    if let Some(config) = exact {
        info!(
            "Found exact config: {}Hz, {} channels",
            target_sample_rate, target_channels
        );
        return Some(cpal::StreamConfig {
            sample_rate: cpal::SampleRate(target_sample_rate),
            channels: target_channels,
            buffer_size: cpal::BufferSize::Default,
        });
    }

    let fallback = configs.first().map(|c| cpal::StreamConfig {
        sample_rate: c.min_sample_rate(),
        channels: c.channels(),
        buffer_size: cpal::BufferSize::Default,
    });

    if let Some(ref config) = fallback {
        info!(
            "Using fallback config: {}Hz, {} channels",
            config.sample_rate.0, config.channels
        );
    }

    fallback
}
