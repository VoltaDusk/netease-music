use rodio::source::{SeekError, Source};
use rodio::{ChannelCount, Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, SampleRate};
use std::f32::consts::PI;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::num::NonZero;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex};
use std::time::Duration;

pub const SPECTRUM_BARS: usize = 64;
const RING_SIZE: usize = 512;
const FFT_N: usize = 128;

struct FftTables {
    hann: [f32; FFT_N],
    bit_rev: [usize; FFT_N],
    twiddle_re: [f32; FFT_N / 2],
    twiddle_im: [f32; FFT_N / 2],
    bin_map: [(usize, usize, f32, f32); SPECTRUM_BARS], // (b0, b1, frac, tilt)
}

static FFT_TABLES: LazyLock<FftTables> = LazyLock::new(|| {
    let mut hann = [0.0f32; FFT_N];
    for j in 0..FFT_N {
        hann[j] = 0.5 * (1.0 - (2.0 * PI * j as f32 / (FFT_N as f32 - 1.0)).cos());
    }
    let mut bit_rev = [0usize; FFT_N];
    let bits = FFT_N.trailing_zeros();
    for i in 0..FFT_N {
        bit_rev[i] = i.reverse_bits() >> (usize::BITS - bits);
    }
    let mut twiddle_re = [0.0f32; FFT_N / 2];
    let mut twiddle_im = [0.0f32; FFT_N / 2];
    for k in 0..(FFT_N / 2) {
        let angle = -2.0 * PI * (k as f32) / (FFT_N as f32);
        twiddle_re[k] = angle.cos();
        twiddle_im[k] = angle.sin();
    }
    let mut bin_map = [(1usize, 1usize, 0.0f32, 1.0f32); SPECTRUM_BARS];
    let max_bin = (FFT_N / 2 - 1) as f32;
    for i in 0..SPECTRUM_BARS {
        let norm = i as f32 / (SPECTRUM_BARS - 1) as f32;
        let f_bin = 1.0 + norm.powf(1.65) * (max_bin - 2.0);
        let b0 = (f_bin.floor() as usize).clamp(1, FFT_N / 2 - 2);
        let b1 = (b0 + 1).min(FFT_N / 2 - 1);
        let frac = (f_bin - b0 as f32).clamp(0.0, 1.0);
        let tilt = 0.78 + norm.powf(0.7) * 0.95;
        bin_map[i] = (b0, b1, frac, tilt);
    }
    FftTables {
        hann,
        bit_rev,
        twiddle_re,
        twiddle_im,
        bin_map,
    }
});

struct PcmRing {
    buf: [f32; RING_SIZE],
    write_pos: usize,
}

impl Default for PcmRing {
    fn default() -> Self {
        Self {
            buf: [0.0; RING_SIZE],
            write_pos: 0,
        }
    }
}

struct SpectrumTapSource<S> {
    inner: S,
    ring: Arc<Mutex<PcmRing>>,
    channels: usize,
    sample_idx: usize,
    local_chunk: [f32; 64],
    local_len: usize,
}

impl<S: Source<Item = f32>> SpectrumTapSource<S> {
    fn new(inner: S, ring: Arc<Mutex<PcmRing>>) -> Self {
        let channels = inner.channels().get().max(1) as usize;
        Self {
            inner,
            ring,
            channels,
            sample_idx: 0,
            local_chunk: [0.0; 64],
            local_len: 0,
        }
    }

    fn flush_chunk(&mut self) {
        if self.local_len == 0 {
            return;
        }
        if let Ok(mut guard) = self.ring.try_lock() {
            for &v in &self.local_chunk[..self.local_len] {
                let pos = guard.write_pos;
                guard.buf[pos] = v;
                guard.write_pos = (pos + 1) % RING_SIZE;
            }
        }
        self.local_len = 0;
    }
}

impl<S: Source<Item = f32>> Iterator for SpectrumTapSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = self.inner.next()?;
        if self.sample_idx % self.channels == 0 {
            self.local_chunk[self.local_len] = sample;
            self.local_len += 1;
            if self.local_len >= self.local_chunk.len() {
                self.flush_chunk();
            }
        }
        self.sample_idx = self.sample_idx.wrapping_add(1);
        Some(sample)
    }
}

impl<S: Source<Item = f32>> Source for SpectrumTapSource<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.local_len = 0;
        self.inner.try_seek(pos)
    }
}

struct StreamState {
    written: u64,
    total_len: Option<u64>,
    done: bool,
    cancelled: bool,
    error: Option<String>,
}

/// Coordinates a background HTTP file writer with a concurrent Rodio `StreamingFileReader`.
pub struct StreamShared {
    state: Mutex<StreamState>,
    cvar: Condvar,
}

impl StreamShared {
    pub fn new(total_len: Option<u64>) -> Self {
        Self {
            state: Mutex::new(StreamState {
                written: 0,
                total_len,
                done: false,
                cancelled: false,
                error: None,
            }),
            cvar: Condvar::new(),
        }
    }

    pub fn set_total_len(&self, total_len: Option<u64>) {
        if let Ok(mut st) = self.state.lock() {
            st.total_len = total_len;
            self.cvar.notify_all();
        }
    }

    pub fn push_written(&self, written: u64) {
        if let Ok(mut st) = self.state.lock() {
            st.written = written;
            self.cvar.notify_all();
        }
    }

    pub fn mark_done(&self, final_len: u64) {
        if let Ok(mut st) = self.state.lock() {
            st.written = final_len;
            st.total_len = Some(final_len);
            st.done = true;
            self.cvar.notify_all();
        }
    }

    pub fn mark_error(&self, err: String) {
        if let Ok(mut st) = self.state.lock() {
            st.error = Some(err);
            st.done = true;
            self.cvar.notify_all();
        }
    }

    pub fn cancel(&self) {
        if let Ok(mut st) = self.state.lock() {
            st.cancelled = true;
            self.cvar.notify_all();
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.state.lock().map(|st| st.cancelled).unwrap_or(true)
    }
}

/// Progressive `Read + Seek` reader backed by an actively-downloading temp file.
/// Allows Rodio/Symphonia to start decoding after the first ~96 KB while the rest
/// of a 50-100 MB lossless FLAC streams in the background.
pub struct StreamingFileReader {
    file: File,
    pos: u64,
    file_pos: u64,
    shared: Arc<StreamShared>,
}

impl StreamingFileReader {
    pub fn open(path: &Path, shared: Arc<StreamShared>) -> io::Result<Self> {
        let file = File::open(path)?;
        Ok(Self {
            file,
            pos: 0,
            file_pos: 0,
            shared,
        })
    }
}

impl Read for StreamingFileReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }

        let avail = {
            let mut st = self
                .shared
                .state
                .lock()
                .map_err(|_| io::Error::other("stream lock poisoned"))?;

            while self.pos >= st.written && !st.done && !st.cancelled {
                st = self
                    .shared
                    .cvar
                    .wait(st)
                    .map_err(|_| io::Error::other("stream condvar poisoned"))?;
            }

            if st.cancelled {
                return Ok(0);
            }
            if self.pos >= st.written {
                if let Some(ref err) = st.error {
                    return Err(io::Error::other(err.clone()));
                }
                return Ok(0);
            }
            (st.written - self.pos) as usize
        };

        if self.file_pos != self.pos {
            self.file.seek(SeekFrom::Start(self.pos))?;
            self.file_pos = self.pos;
        }

        let to_read = buf.len().min(avail);
        let n = self.file.read(&mut buf[..to_read])?;
        self.pos += n as u64;
        self.file_pos += n as u64;
        Ok(n)
    }
}

impl Seek for StreamingFileReader {
    fn seek(&mut self, style: SeekFrom) -> io::Result<u64> {
        let target: i64 = match style {
            SeekFrom::Start(offset) => offset as i64,
            SeekFrom::Current(delta) => (self.pos as i64).saturating_add(delta),
            SeekFrom::End(delta) => {
                let mut st = self
                    .shared
                    .state
                    .lock()
                    .map_err(|_| io::Error::other("stream lock poisoned"))?;
                while st.total_len.is_none() && !st.done && !st.cancelled {
                    st = self
                        .shared
                        .cvar
                        .wait(st)
                        .map_err(|_| io::Error::other("stream condvar poisoned"))?;
                }
                if st.cancelled {
                    return Err(io::Error::new(io::ErrorKind::Interrupted, "stream cancelled"));
                }
                let len = st.total_len.unwrap_or(st.written) as i64;
                len.saturating_add(delta)
            }
        };

        if target < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid seek to negative position",
            ));
        }
        self.pos = target as u64;
        Ok(self.pos)
    }
}

pub fn build_streaming_decoder(
    path: &Path,
    shared: Arc<StreamShared>,
    byte_len: Option<u64>,
    hint: Option<&str>,
) -> Result<(Decoder<StreamingFileReader>, Option<f64>), String> {
    let reader = StreamingFileReader::open(path, shared)
        .map_err(|e| format!("音频流打开失败: {}", e))?;
    let mut builder = Decoder::builder().with_data(reader).with_seekable(true);
    if let Some(len) = byte_len.filter(|&l| l > 0) {
        builder = builder.with_byte_len(len);
    }
    if let Some(ext) = hint.filter(|s| !s.is_empty()) {
        builder = builder.with_hint(ext);
    }
    let decoder = builder
        .build()
        .map_err(|e| format!("音频解码失败: {}", e))?;
    let total_dur = decoder.total_duration().map(|d| d.as_secs_f64());
    Ok((decoder, total_dur))
}

pub struct AudioEngine {
    _sink_handle: Option<MixerDeviceSink>,
    player: Option<Player>,
    ring: Arc<Mutex<PcmRing>>,
    has_track: AtomicBool,
    volume: Mutex<f32>,
    muted: AtomicBool,
    duration_ms: AtomicU64,
    bar_heights: Mutex<[f32; SPECTRUM_BARS]>,
    peak_heights: Mutex<[f32; SPECTRUM_BARS]>,
    peak_drops: Mutex<[f32; SPECTRUM_BARS]>,
}

impl AudioEngine {
    pub fn new(initial_volume: f32) -> Self {
        let (sink_handle, player) = match DeviceSinkBuilder::open_default_sink() {
            Ok(mut handle) => {
                handle.log_on_drop(false);
                let player = Player::connect_new(handle.mixer());
                player.set_volume(initial_volume);
                (Some(handle), Some(player))
            }
            Err(err) => {
                eprintln!("[Audio] Failed to open default audio output: {}", err);
                (None, None)
            }
        };

        Self {
            _sink_handle: sink_handle,
            player,
            ring: Arc::new(Mutex::new(PcmRing::default())),
            has_track: AtomicBool::new(false),
            volume: Mutex::new(initial_volume),
            muted: AtomicBool::new(initial_volume <= 0.0),
            duration_ms: AtomicU64::new(0),
            bar_heights: Mutex::new([0.0; SPECTRUM_BARS]),
            peak_heights: Mutex::new([0.0; SPECTRUM_BARS]),
            peak_drops: Mutex::new([0.0; SPECTRUM_BARS]),
        }
    }

    pub fn play_streaming_decoder(
        &self,
        decoder: Decoder<StreamingFileReader>,
        total_dur: Option<f64>,
        seek_to: Option<Duration>,
        auto_play: bool,
    ) -> Result<(), String> {
        let Some(player) = self.player.as_ref() else {
            return Err("未检测到可用的系统音频输出设备".into());
        };

        if let Some(secs) = total_dur {
            self.duration_ms.store((secs * 1000.0) as u64, Ordering::Relaxed);
        } else {
            self.duration_ms.store(0, Ordering::Relaxed);
        }

        let tapped = SpectrumTapSource::new(decoder, self.ring.clone());

        player.clear();
        let vol = if self.muted.load(Ordering::Relaxed) {
            0.0
        } else {
            *self.volume.lock().unwrap()
        };
        player.set_volume(vol);
        player.append(tapped);

        if let Some(pos) = seek_to {
            let _ = player.try_seek(pos);
        }

        if auto_play {
            player.play();
        } else {
            player.pause();
        }
        self.has_track.store(true, Ordering::Relaxed);
        Ok(())
    }

    pub fn play(&self) {
        if let Some(player) = self.player.as_ref() {
            player.play();
        }
    }

    pub fn pause(&self) {
        if let Some(player) = self.player.as_ref() {
            player.pause();
        }
    }

    pub fn stop(&self) {
        self.has_track.store(false, Ordering::Relaxed);
        if let Some(player) = self.player.as_ref() {
            player.clear();
        }
        if let Ok(mut ring) = self.ring.lock() {
            ring.buf.fill(0.0);
        }
    }

    pub fn seek(&self, seconds: f64) -> bool {
        if let Some(player) = self.player.as_ref() {
            let dur = Duration::from_secs_f64(seconds.max(0.0));
            return player.try_seek(dur).is_ok();
        }
        false
    }

    pub fn set_volume(&self, vol: f32, muted: bool) {
        let clamped = vol.clamp(0.0, 1.0);
        if let Ok(mut v) = self.volume.lock() {
            *v = clamped;
        }
        self.muted.store(muted, Ordering::Relaxed);
        if let Some(player) = self.player.as_ref() {
            player.set_volume(if muted { 0.0 } else { clamped });
        }
    }

    pub fn position_secs(&self) -> f64 {
        self.player
            .as_ref()
            .map(|p| p.get_pos().as_secs_f64())
            .unwrap_or(0.0)
    }

    pub fn is_playing(&self) -> bool {
        self.player
            .as_ref()
            .map(|p| !p.is_paused() && !p.empty())
            .unwrap_or(false)
    }

    pub fn has_finished(&self) -> bool {
        if !self.has_track.load(Ordering::Relaxed) {
            return false;
        }
        let finished = self
            .player
            .as_ref()
            .map(|p| p.empty())
            .unwrap_or(false);
        if finished {
            self.has_track.store(false, Ordering::Relaxed);
        }
        finished
    }

    /// Computes smoothed 64-band spectrum levels & peak caps from live PCM audio
    pub fn sample_spectrum(&self, dt_ms: f32) -> ([f32; SPECTRUM_BARS], [f32; SPECTRUM_BARS]) {
        let active = self.is_playing()
            && !self.muted.load(Ordering::Relaxed)
            && *self.volume.lock().unwrap() > 0.0;

        let mut samples = [0.0f32; 256];
        if active {
            if let Ok(ring) = self.ring.try_lock() {
                let start = (ring.write_pos + RING_SIZE - 256) % RING_SIZE;
                for i in 0..256 {
                    samples[i] = ring.buf[(start + i) % RING_SIZE];
                }
            }
        }

        let mut bars = self.bar_heights.lock().unwrap();
        let mut peaks = self.peak_heights.lock().unwrap();
        let mut drops = self.peak_drops.lock().unwrap();
        let dt_scale = (dt_ms / 16.0).clamp(0.4, 2.5);

        if active {
            // Fast 128-point Radix-2 Cooley-Tukey FFT with precomputed Hann & twiddle tables
            let tbl = &*FFT_TABLES;
            let mut rms = 0.0f32;
            let mut re = [0.0f32; FFT_N];
            let mut im = [0.0f32; FFT_N];
            for j in 0..FFT_N {
                let x = samples[j * 2];
                rms += x * x;
                re[tbl.bit_rev[j]] = x * tbl.hann[j];
            }
            rms = (rms / FFT_N as f32).sqrt();
            // Gentle AGC so quieter acoustic songs and loud pop songs both animate vividly
            let agc = (0.19 / rms.max(0.035)).clamp(0.75, 3.2);

            let mut len = 2usize;
            while len <= FFT_N {
                let half = len >> 1;
                let step = FFT_N / len;
                let mut i = 0;
                while i < FFT_N {
                    for k in 0..half {
                        let tw_idx = k * step;
                        let wr = tbl.twiddle_re[tw_idx];
                        let wi = tbl.twiddle_im[tw_idx];
                        let u_re = re[i + k];
                        let u_im = im[i + k];
                        let v_re = re[i + k + half];
                        let v_im = im[i + k + half];
                        let t_re = wr * v_re - wi * v_im;
                        let t_im = wr * v_im + wi * v_re;
                        re[i + k] = u_re + t_re;
                        im[i + k] = u_im + t_im;
                        re[i + k + half] = u_re - t_re;
                        im[i + k + half] = u_im - t_im;
                    }
                    i += len;
                }
                len <<= 1;
            }

            let inv_norm = 1.0 / (FFT_N as f32 * 0.16);
            let mut mags = [0.0f32; FFT_N / 2];
            for k in 1..(FFT_N / 2) {
                mags[k] = (re[k] * re[k] + im[k] * im[k]).sqrt() * inv_norm;
            }

            let mut raw_targets = [0.0f32; SPECTRUM_BARS];
            for i in 0..SPECTRUM_BARS {
                let (b0, b1, frac, tilt) = tbl.bin_map[i];
                let mag = mags[b0] * (1.0 - frac) + mags[b1] * frac;
                raw_targets[i] = (mag * agc * tilt).powf(0.78).clamp(0.03, 1.0);
            }

            // Spatial smoothing kernel [0.16, 0.68, 0.16] for fluid organic motion
            for i in 0..SPECTRUM_BARS {
                let prev = if i > 0 { raw_targets[i - 1] } else { raw_targets[i] };
                let next = if i + 1 < SPECTRUM_BARS {
                    raw_targets[i + 1]
                } else {
                    raw_targets[i]
                };
                let target = prev * 0.16 + raw_targets[i] * 0.68 + next * 0.16;

                if target > bars[i] {
                    bars[i] += (target - bars[i]) * (0.48 * dt_scale).min(0.9);
                } else {
                    bars[i] += (target - bars[i]) * (0.14 * dt_scale).min(0.45);
                }

                if bars[i] >= peaks[i] {
                    peaks[i] = bars[i];
                    drops[i] = 0.0;
                } else {
                    drops[i] += 0.0011 * dt_scale;
                    peaks[i] = (peaks[i] - drops[i]).max(bars[i]);
                }
            }
        } else {
            for i in 0..SPECTRUM_BARS {
                bars[i] *= (1.0 - 0.16 * dt_scale).max(0.0);
                peaks[i] *= (1.0 - 0.16 * dt_scale).max(0.0);
                if bars[i] < 0.005 {
                    bars[i] = 0.0;
                }
                if peaks[i] < 0.005 {
                    peaks[i] = 0.0;
                }
            }
        }

        (*bars, *peaks)
    }
}

#[allow(dead_code)]
fn _nonzero_check() -> Option<NonZero<u16>> {
    NonZero::new(2)
}
