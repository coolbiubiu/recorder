#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

mod app;
mod audio;
mod config;
mod encoder;
mod pipeline;
mod state;

use app::LiteRecordApp;
use config::Config;
use log::info;
use simplelog::{ColorChoice, Config as LogConfig, LevelFilter, TermLogger, TerminalMode};

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "NotoSansCJK".to_owned(),
        egui::FontData::from_static(include_bytes!(
            "../assets/NotoSansSC-Regular.ttf"
        )),
    );

    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "NotoSansCJK".to_owned());

    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("NotoSansCJK".to_owned());

    ctx.set_fonts(fonts);
}

fn main() -> anyhow::Result<()> {
    TermLogger::init(
        LevelFilter::Info,
        LogConfig::default(),
        TerminalMode::Mixed,
        ColorChoice::Auto,
    )?;

    info!("LiteRecord starting...");

    let config = Config::load().unwrap_or_default();

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 309.0])
            .with_min_inner_size([500.0, 309.0])
            .with_title("LiteRecord"),
        ..Default::default()
    };

    eframe::run_native(
        "LiteRecord",
        native_options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(LiteRecordApp::new(cc, config)))
        }),
    )
    .map_err(|e| anyhow::anyhow!("Failed to run app: {}", e))
}
