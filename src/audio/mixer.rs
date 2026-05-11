use tracing::info;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct AudioMixer {
    microphone_volume: f32,
    system_volume: f32,
    target_channels: u16,
    running: AtomicBool,
}

impl AudioMixer {
    pub fn new(microphone_volume: f32, system_volume: f32, target_channels: u16) -> Self {
        Self {
            microphone_volume,
            system_volume,
            target_channels,
            running: AtomicBool::new(false),
        }
    }

    pub fn mix(
        &self,
        mic_samples: &[f32],
        sys_samples: Option<&[f32]>,
        output: &mut Vec<f32>,
    ) {
        output.clear();

        let has_mic = !mic_samples.is_empty();
        let has_sys = sys_samples.map_or(false, |s| !s.is_empty());

        if has_mic && has_sys {
            let sys = sys_samples.unwrap();
            let max_len = mic_samples.len().max(sys.len());
            output.reserve(max_len);

            for i in 0..max_len {
                let mic = if i < mic_samples.len() {
                    mic_samples[i] * self.microphone_volume
                } else {
                    0.0
                };

                let sys = if i < sys.len() {
                    sys[i] * self.system_volume
                } else {
                    0.0
                };

                let mixed = (mic + sys).clamp(-1.0, 1.0);
                output.push(mixed);
            }
        } else if has_sys {
            let sys = sys_samples.unwrap();
            if self.system_volume == 1.0 {
                output.extend_from_slice(sys);
            } else {
                output.reserve(sys.len());
                for &sample in sys {
                    output.push((sample * self.system_volume).clamp(-1.0, 1.0));
                }
            }
        } else if has_mic {
            if self.microphone_volume == 1.0 {
                output.extend_from_slice(mic_samples);
            } else {
                output.reserve(mic_samples.len());
                for &sample in mic_samples {
                    output.push((sample * self.microphone_volume).clamp(-1.0, 1.0));
                }
            }
        }
    }

    pub fn calculate_levels(samples: &[f32], channels: u16) -> (f32, f32) {
        if samples.is_empty() {
            return (0.0, 0.0);
        }

        if channels == 1 {
            let sum: f32 = samples.iter().map(|s| s.abs()).sum();
            let avg = sum / samples.len() as f32;
            (avg, avg)
        } else {
            let mut left_sum = 0.0f32;
            let mut right_sum = 0.0f32;
            let mut left_count = 0usize;
            let mut right_count = 0usize;

            for (i, sample) in samples.iter().enumerate() {
                if i % 2 == 0 {
                    left_sum += sample.abs();
                    left_count += 1;
                } else {
                    right_sum += sample.abs();
                    right_count += 1;
                }
            }

            let left = if left_count > 0 {
                left_sum / left_count as f32
            } else {
                0.0
            };
            let right = if right_count > 0 {
                right_sum / right_count as f32
            } else {
                0.0
            };

            (left, right)
        }
    }

    pub fn set_microphone_volume(&mut self, volume: f32) {
        self.microphone_volume = volume.clamp(0.0, 1.0);
    }

    pub fn set_system_volume(&mut self, volume: f32) {
        self.system_volume = volume.clamp(0.0, 1.0);
    }

    pub fn start(&self) {
        self.running.store(true, Ordering::SeqCst);
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }
}
