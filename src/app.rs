use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crossbeam_channel::{bounded, Receiver, Sender};
use eframe::egui;
use tracing::{error, info, warn};

use crate::audio::device::{get_default_input_device, get_default_output_device};
use crate::audio::microphone::MicrophoneCapture;
use crate::audio::mixer::AudioMixer;
use crate::audio::system_audio::SystemAudioCapture;
use crate::config::{AudioFormat, Config};
use crate::encoder::{create_encoder, AudioEncoder};
use crate::state::{AppState, RecordingState};

pub struct LiteRecordApp {
    state: Arc<AppState>,
    format_options: Vec<String>,
    status_message: String,
}

impl LiteRecordApp {
    pub fn new(_cc: &eframe::CreationContext<'_>, config: Config) -> Self {
        let state = AppState::new(config);

        Self {
            state,
            format_options: AudioFormat::all().iter().map(|f| f.name().to_string()).collect(),
            status_message: String::from("就绪"),
        }
    }

    fn start_recording(&mut self) {
        let state = self.state.clone();
        let config = state.get_config();

        let mic_enabled = state.microphone_enabled.load(Ordering::SeqCst);
        let sys_enabled = state.system_enabled.load(Ordering::SeqCst);

        if !mic_enabled && !sys_enabled {
            state.set_state(RecordingState::Error("请至少选择一个输入源".to_string()));
            self.status_message = "错误：请至少选择一个输入源".to_string();
            return;
        }

        let save_dir = config.save_directory();
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let filename = format!("LiteRecord_{}.{}", timestamp, config.output_format.extension());
        let filepath = save_dir.join(&filename);

        info!("Starting recording to: {:?}", filepath);

        state.start_recording();
        self.status_message = "录音中...".to_string();

        let timer_state = state.clone();
        thread::spawn(move || {
            while timer_state.recording.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_secs(1));
                if timer_state.get_state().is_recording() {
                    timer_state.elapsed_seconds.fetch_add(1, Ordering::SeqCst);
                }
            }
        });

        let record_state = state.clone();
        thread::spawn(move || {
            let result = Self::run_recording_pipeline(
                &record_state,
                &config,
                mic_enabled,
                sys_enabled,
                filepath,
            );

            if let Err(e) = result {
                error!("Recording error: {}", e);
                record_state.set_state(RecordingState::Error(e.to_string()));
            }
        });
    }

    fn run_recording_pipeline(
        state: &Arc<AppState>,
        config: &Config,
        mic_enabled: bool,
        sys_enabled: bool,
        filepath: std::path::PathBuf,
    ) -> anyhow::Result<()> {
        let mut mic_capture: Option<MicrophoneCapture> = None;
        let mut sys_capture: Option<SystemAudioCapture> = None;

        if mic_enabled {
            if let Some(device) = get_default_input_device() {
                match MicrophoneCapture::new(&device, config.sample_rate, config.channels) {
                    Ok(capture) => {
                        let mut capture = capture;
                        capture.start()?;
                        mic_capture = Some(capture);
                        info!("Microphone capture started");
                    }
                    Err(e) => warn!("Failed to start microphone: {}", e),
                }
            }
        }

        if sys_enabled {
            if let Some(device) = get_default_output_device() {
                match SystemAudioCapture::new(&device, config.sample_rate, config.channels) {
                    Ok(capture) => {
                        let mut capture = capture;
                        capture.start()?;
                        sys_capture = Some(capture);
                        info!("System audio capture started");
                    }
                    Err(e) => warn!("Failed to start system audio: {}", e),
                }
            }
        }

        let actual_sample_rate = sys_capture.as_ref()
            .map(|c| c.sample_rate())
            .or_else(|| mic_capture.as_ref().map(|c| c.sample_rate()))
            .unwrap_or(config.sample_rate);

        let actual_channels = sys_capture.as_ref()
            .map(|c| c.channels())
            .or_else(|| mic_capture.as_ref().map(|c| c.channels()))
            .unwrap_or(config.channels);

        info!("Recording at {}Hz, {} channels", actual_sample_rate, actual_channels);

        let mut encoder = create_encoder(
            config.output_format,
            actual_sample_rate,
            actual_channels,
            &filepath,
        )?;

        let only_mic = mic_capture.is_some() && sys_capture.is_none();
        let only_sys = mic_capture.is_none() && sys_capture.is_some();
        let both = mic_capture.is_some() && sys_capture.is_some();

        let mut mixed_buffer = Vec::with_capacity(4096);
        let mixer = AudioMixer::new(
            config.microphone_volume,
            config.system_volume,
            actual_channels,
        );

        while state.recording.load(Ordering::SeqCst) {
            if only_mic {
                if let Some(mic) = mic_capture.as_mut() {
                    if let Ok(samples) = mic.try_receive() {
                        let (left, right) = AudioMixer::calculate_levels(&samples, actual_channels);
                        *state.level_left.lock() = left;
                        *state.level_right.lock() = right;

                        match encoder.write_samples(&samples) {
                            Ok(bytes) => {
                                state.bytes_written.fetch_add(bytes as u64, Ordering::SeqCst);
                            }
                            Err(e) => {
                                error!("Encoder write error: {}", e);
                                break;
                            }
                        }
                    }
                }
            } else if only_sys {
                if let Some(sys) = sys_capture.as_mut() {
                    if let Ok(samples) = sys.try_receive() {
                        let (left, right) = AudioMixer::calculate_levels(&samples, actual_channels);
                        *state.level_left.lock() = left;
                        *state.level_right.lock() = right;

                        match encoder.write_samples(&samples) {
                            Ok(bytes) => {
                                state.bytes_written.fetch_add(bytes as u64, Ordering::SeqCst);
                            }
                            Err(e) => {
                                error!("Encoder write error: {}", e);
                                break;
                            }
                        }
                    }
                }
            } else if both {
                let mic_samples = mic_capture.as_mut().and_then(|c| c.try_receive().ok());
                let sys_samples = sys_capture.as_mut().and_then(|c| c.try_receive().ok());

                if mic_samples.is_none() && sys_samples.is_none() {
                    thread::sleep(Duration::from_millis(1));
                    continue;
                }

                let mic = mic_samples.as_deref().unwrap_or(&[]);
                let sys = sys_samples.as_deref();

                mixer.mix(mic, sys, &mut mixed_buffer);

                if !mixed_buffer.is_empty() {
                    let (left, right) = AudioMixer::calculate_levels(&mixed_buffer, actual_channels);
                    *state.level_left.lock() = left;
                    *state.level_right.lock() = right;

                    match encoder.write_samples(&mixed_buffer) {
                        Ok(bytes) => {
                            state.bytes_written.fetch_add(bytes as u64, Ordering::SeqCst);
                        }
                        Err(e) => {
                            error!("Encoder write error: {}", e);
                            break;
                        }
                    }
                }
            } else {
                thread::sleep(Duration::from_millis(10));
            }
        }

        encoder.finish()?;

        if let Some(mut c) = mic_capture {
            c.stop();
        }
        if let Some(mut c) = sys_capture {
            c.stop();
        }

        state.reset();
        info!("Recording finished: {:?}", filepath);

        Ok(())
    }

    fn stop_recording(&mut self) {
        self.state.stop_recording();
        self.status_message = "正在保存...".to_string();
    }
}

impl eframe::App for LiteRecordApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("LiteRecord");
            });

            ui.separator();
            ui.add_space(5.0);

            ui.horizontal(|ui| {
                ui.group(|ui| {
                    ui.label(egui::RichText::new("输入源").strong());
                    ui.add_space(3.0);

                    let mut mic_enabled = self.state.microphone_enabled.load(Ordering::SeqCst);
                    let mut sys_enabled = self.state.system_enabled.load(Ordering::SeqCst);

                    if ui.checkbox(&mut mic_enabled, "麦克风").clicked() {
                        self.state.microphone_enabled.store(mic_enabled, Ordering::SeqCst);
                    }

                    if ui.checkbox(&mut sys_enabled, "系统声音").clicked() {
                        self.state.system_enabled.store(sys_enabled, Ordering::SeqCst);
                    }
                });

                ui.group(|ui| {
                    ui.label(egui::RichText::new("输出格式").strong());
                    ui.add_space(3.0);

                    let config = self.state.get_config();
                    let formats = AudioFormat::all();

                    ui.horizontal_wrapped(|ui| {
                        for format in formats.iter() {
                            let is_selected = config.output_format == *format;
                            if ui.selectable_label(is_selected, format.name()).clicked() {
                                self.state.update_config(|c| c.output_format = *format);
                            }
                        }
                    });
                });
            });

            ui.add_space(8.0);

            ui.group(|ui| {
                ui.label(egui::RichText::new("录音电平").strong());
                ui.add_space(3.0);

                let left = *self.state.level_left.lock();
                let right = *self.state.level_right.lock();

                ui.horizontal(|ui| {
                    ui.label("L:");
                    ui.add(egui::ProgressBar::new(left).desired_width(ui.available_width() * 0.4));
                    ui.label("R:");
                    ui.add(egui::ProgressBar::new(right).desired_width(ui.available_width() * 0.4));
                });
            });

            ui.add_space(10.0);

            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(format!("录音时长: {}", self.state.format_elapsed())).monospace().size(18.0));
                ui.label(egui::RichText::new(format!("文件大小: {}", self.state.format_size())).monospace().size(14.0));
            });

            ui.add_space(10.0);

            let state = self.state.get_state();
            let is_recording = state.is_recording();

            ui.horizontal(|ui| {
                ui.set_min_width(ui.available_width());

                if !is_recording {
                    if ui.add_sized([ui.available_width() * 0.4, 45.0], egui::Button::new(egui::RichText::new("● 录制").color(egui::Color32::WHITE).strong()).fill(egui::Color32::RED)).clicked() {
                        self.start_recording();
                    }
                } else {
                    if ui.add_sized([ui.available_width() * 0.4, 45.0], egui::Button::new(egui::RichText::new("■ 停止").color(egui::Color32::WHITE).strong()).fill(egui::Color32::DARK_RED)).clicked() {
                        self.stop_recording();
                    }
                }

                ui.add_space(10.0);

                if ui.add_sized([ui.available_width() * 0.35, 45.0], egui::Button::new("📁 打开目录")).clicked() {
                    let save_dir = self.state.get_config().save_directory();
                    if let Err(e) = std::fs::create_dir_all(&save_dir) {
                        warn!("Failed to create directory: {}", e);
                    }
                    if let Err(e) = open::that(&save_dir) {
                        warn!("Failed to open directory: {}", e);
                        self.status_message = format!("无法打开目录: {}", e);
                    } else {
                        self.status_message = format!("已打开: {:?}", save_dir);
                    }
                }
            });

            ui.add_space(5.0);

            if let RecordingState::Error(msg) = state {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("错误: {}", msg)).color(egui::Color32::RED));
                    if ui.button("清除").clicked() {
                        self.state.reset();
                    }
                });
            }

            ui.separator();
            ui.small(&self.status_message);
        });

        if self.state.get_state().is_recording() {
            ctx.request_repaint();
        }
    }
}
