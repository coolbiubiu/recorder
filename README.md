# LiteRecord

跨平台轻量级录音工具，使用 Rust 编写。

## 功能特性

- **多输入源**：支持麦克风、系统声音录制，可同时录制并混合
- **多格式输出**：支持 WAV、FLAC、MP3、OGG 四种音频格式
- **跨平台**：支持 Windows、macOS、Linux
- **高性能**：使用 mimalloc 内存分配器，流式处理，低资源占用
- **实时电平显示**：录制过程中显示左右声道电平
- **简洁界面**：基于 egui 的轻量级 GUI

## 系统要求

- Rust 1.75+
- Windows: Visual Studio Build Tools
- macOS: Xcode Command Line Tools
- Linux:
  - build-essential
  - pkg-config
  - libasound2-dev (ALSA)
  - libpulse-dev (PulseAudio)

## 构建

```bash
# 开发模式
cargo run

# 发布模式（极致优化）
cargo build --release
```

## 使用方法

1. 选择输入源（麦克风/系统声音）
2. 选择输出格式（WAV/FLAC/MP3/OGG）
3. 点击"录制"按钮开始录音
4. 点击"停止"按钮结束录音
5. 录音文件保存在 `~/.literecord/recordings/` 目录

## 项目结构

```
src/
├── main.rs              # 入口文件
├── app.rs               # GUI 应用主逻辑
├── config.rs            # 配置管理
├── state.rs             # 全局状态管理
├── audio/
│   ├── device.rs        # 音频设备枚举与管理
│   ├── microphone.rs    # 麦克风捕获
│   ├── mixer.rs         # 音频混合器
│   └── system_audio/    # 系统声音捕获（跨平台）
├── encoder/
│   ├── wav.rs           # WAV 编码器
│   ├── flac.rs          # FLAC 编码器
│   ├── mp3.rs           # MP3 编码器
│   └── ogg.rs           # OGG 编码器
└── pipeline/
    ├── ring_buffer.rs   # 环形缓冲区
    └── writer.rs        # 文件写入器
```

## 技术栈

- **GUI**: egui + eframe
- **音频捕获**: cpal
- **音频编码**: hound (WAV), 自定义编码器 (FLAC/MP3/OGG)
- **并发**: crossbeam-channel, parking_lot
- **内存分配**: mimalloc

## 许可证

MIT
