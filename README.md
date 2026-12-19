# 云音乐

纯 Rust + **GPUI**（Zed 同款 GPU 加速原生界面框架）重构的网易云音乐桌面端，**不依赖 WebView2 / Chromium 内核**，降低内存占用与启动耗时。

## 核心特性

- **零 WebView2 / 零前端运行时**：单进程纯 Rust 原生窗口（DirectX / GPU 渲染），彻底告别多进程浏览器内存开销。
- **原生音频解码与实时频谱**：基于 `rodio` + `symphonia` 纯 Rust 音频管线，支持 MP3 / FLAC / AAC / OGG / WAV 解码、精准拖拽进度跳转、无损/Hi-Res 音质切换，并通过实时 PCM 采样驱动 64 频段音频频谱（频谱柱 / 声波 / 对称三模式）。




## 构建与运行

```powershell
# 开发模式快速运行
cd gpui-client
cargo run

# 编译 Release 正式版（输出至 target/release/cloudmusic-gpui.exe）
cargo build --release
```
