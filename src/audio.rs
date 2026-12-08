use anyhow::{Context, Result};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::time::Duration;

pub struct AudioEngine {
    _stream: OutputStream,
    stream_handle: OutputStreamHandle,
    sink: Option<Sink>,
    volume: f32,
    duration: Duration,
    current_path: Option<String>,
}

impl AudioEngine {
    pub fn new() -> Result<Self> {
        let (_stream, stream_handle) =
            OutputStream::try_default().context("Failed to initialize audio output")?;
        Ok(Self {
            _stream,
            stream_handle,
            sink: None,
            volume: 0.8,
            duration: Duration::ZERO,
            current_path: None,
        })
    }

    pub fn load_and_play(&mut self, path: &str) -> Result<()> {
        let file = File::open(path).context("Failed to open audio file")?;
        let source = Decoder::new(BufReader::new(file)).context("Failed to decode audio file")?;

        self.duration = source.total_duration().unwrap_or(Duration::ZERO);
        self.current_path = Some(path.to_string());

        let sink = Sink::try_new(&self.stream_handle).context("Failed to create audio sink")?;
        sink.set_volume(self.volume);
        sink.append(source);

        if let Some(old) = self.sink.take() {
            old.stop();
        }
        self.sink = Some(sink);

        Ok(())
    }

    pub fn toggle_pause(&self) {
        if let Some(ref sink) = self.sink {
            if sink.is_paused() {
                sink.play();
            } else {
                sink.pause();
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self.current_path = None;
        self.duration = Duration::ZERO;
    }

    pub fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.0);
        if let Some(ref sink) = self.sink {
            sink.set_volume(self.volume);
        }
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn is_paused(&self) -> bool {
        self.sink.as_ref().map_or(false, |s| s.is_paused())
    }

    pub fn is_finished(&self) -> bool {
        self.sink.as_ref().map_or(true, |s| s.empty())
    }

    pub fn position(&self) -> Duration {
        self.sink
            .as_ref()
            .map(|s| s.get_pos())
            .unwrap_or(Duration::ZERO)
    }

    pub fn duration(&self) -> Duration {
        self.duration
    }

    pub fn current_path(&self) -> Option<&str> {
        self.current_path.as_deref()
    }
}
