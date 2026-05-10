一、技术栈最终选型
核心选型理由
放弃 C++：内存不安全、跨平台编译繁琐、开发维护成本高
放弃 Go：带 GC 垃圾回收，音频低延迟场景易卡顿，音频生态偏弱
选定 Rust：无 GC、零开销抽象、性能比肩 C++；跨平台编译简单；音频生态成熟；编译单文件、体积小、资源占用极低
依赖库清单（全部开源、持续更新、地址有效）
表格
模块	Rust 库	作用
跨平台音频采集	cpal	自动适配 Windows/WASAPI、macOS/CoreAudio、Linux/PulseWire/PulseAudio，枚举麦克风 / 系统混音设备
音频文件读写	hound	无损 WAV 编解码，轻量高效
多格式编码	symphonia + symphonia-bundle-mp3	支持 MP3/FLAC/OGG 解码编码
跨平台极简 GUI	egui + eframe	纯 Rust 绘制，无系统依赖、体积小、启动快、三平台统一界面
路径 / 时间处理	std::path + chrono	自动生成时间戳文件名、自定义保存路径
音频混音	自研极简算法	麦克风 + 系统音频实时混合，极低 CPU 消耗
二、整体架构设计
1. 架构分层（解耦易维护）
plaintext
LiteRecord
├── 表现层（GUI）  egui 界面交互：音源选择、格式选择、录制控制、路径选择
├── 业务层        录音控制、音频设备枚举、混音逻辑、文件管理
├── 底层核心层    cpal 音频采集、symphonia/hound 音频编码写入
└── 跨平台适配    库自动适配三平台，无需手写平台兼容代码
2. 目录结构
plaintext
lite-record/
├── Cargo.toml          # 项目依赖配置
├── README.md
├── LiteRecord_DEV.md   # 本开发文档
└── src/
    ├── main.rs         # 程序入口、GUI 主循环
    ├── audio/
    │   ├── device.rs   # 枚举麦克风、系统音频设备
    │   ├── recorder.rs# 音频采集、暂停、停止核心逻辑
    │   ├── mixer.rs    # 双音源混音算法
    │   └── encoder.rs  # 多格式编码适配
    ├── config.rs       # 全局配置：音源类型、音频格式、保存路径
    └── utils.rs        # 时间戳、文件路径工具函数
3. 核心功能流程
程序启动 → 加载 GUI → 自动枚举本机所有音频输入 / 系统混音设备
用户选择：仅麦克风 / 仅系统声音 / 混合录制
用户选择音频格式：WAV / MP3 / FLAC / OGG
选择本地保存文件夹
点击开始录制 → 启动 cpal 音频流采集
若为混合模式：实时混音算法合并两路音频流
音频帧送入编码器 → 流式写入本地文件
支持暂停 / 继续 → 停止录制 → 自动完成文件收尾保存
三、功能规格
1. 核心录制功能
录制源三选一：麦克风单独录制、系统声音单独录制、同时混合录制
录制控制：开始 / 暂停 / 继续 / 停止
实时显示录制时长
2. 音频格式支持
WAV（无损无压缩）
MP3（高压缩通用格式）
FLAC（无损压缩）
OGG（开源高压缩格式）
3. 本地文件能力
自定义本地保存目录
自动按时间戳命名：2026-05-10_15-30-22.wav
录制完成无冗余缓存，直接落盘
4. 性能资源指标
空闲内存占用：＜20MB
录制 CPU 占用：＜5%
程序启动速度：＜0.3s
编译单文件绿色免安装，无依赖
四、关键技术设计
1. 音源枚举逻辑
通过 cpal 遍历系统所有音频设备，区分：
输入设备：麦克风
循环设备（Loopback）：系统内录声音
自动适配 Windows/macOS/Linux 不同平台的内录设备标识。
2. 极简混音算法
双通道音频采样点线性均衡混合，无复杂音效处理，性能拉满：
rust
运行
// 伪代码：左右声道采样点混合
fn mix_sample(mic: f32, system: f32) -> f32 {
    (mic * 0.5) + (system * 0.5)
}
3. 流式编码
不缓存整段音频，采集一帧编码写入一帧，低内存占用，支持长时间录制。
五、Cargo.toml 完整配置
可直接复制使用
toml
[
package
]
name = "lite-record"
version = "0.1.0"
edition = "2021"
description = "跨平台轻量录音工具，支持麦克风/系统声音/混合录制"
license = "MIT"

[
dependencies
]
# 音频采集
cpal = "0.15"
# GUI 框架
egui = "0.22"
eframe = "0.22"
# WAV 编解码
hound = "3.5"
# 多格式编码
symphonia = { version = "0.5", features = ["mp3", "flac", "ogg"] }
symphonia-bundle-mp3 = "0.5"
# 时间处理
chrono = "0.4"
# 异步与基础工具
tokio = { version = "1.0", features = ["rt-multi-thread"] }
std-ext = "0.1"
六、编译与部署
1. 本地开发编译
bash
运行
# 调试运行
cargo run

# 发布编译（单文件）
cargo build --release
2. 跨平台交叉编译
Rust 支持一键编译三平台二进制：
Windows：x86_64-pc-windows-msvc
macOS：x86_64-apple-darwin / aarch64-apple-darwin
Linux：x86_64-unknown-linux-gnu
编译后为单可执行文件，绿色免安装，无任何额外依赖。
七、为什么这套方案最优
Rust + cpal + egui 纯 Rust 栈，无 C/C++ 依赖纠缠
完美满足：选麦克风 / 系统 / 混合 + 多格式 + 跨平台 + 低资源
开发效率远高于 C++，性能持平
编译单文件，分发简单，无安装包冗余
所有依赖开源长期维护，无失效仓库、无兼容坑
八、下一步开发计划
初始化项目，粘贴 Cargo.toml 配置
实现音频设备枚举模块
完成基础 WAV 录制核心逻辑
接入 egui 极简界面
实现混音、MP3/FLAC/OGG 多格式适配
三平台编译测试、性能优化

