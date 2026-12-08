use std::path::{Path, PathBuf};

use anyhow::Result;
use crossterm::event::{Event, KeyCode};

use crate::audio::AudioEngine;
use crate::playlist::{self, Playlist, RepeatMode, Track};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Playlist,
    Browser,
}

pub struct BrowserState {
    pub current_dir: PathBuf,
    pub entries: Vec<PathBuf>,
    pub selection: usize,
}

impl BrowserState {
    pub fn new() -> Self {
        let current_dir = default_music_dir();
        let mut state = Self {
            current_dir,
            entries: Vec::new(),
            selection: 0,
        };
        state.refresh();
        state
    }

    pub fn refresh(&mut self) {
        self.entries.clear();

        if self.current_dir.parent().is_some() {
            self.entries.push(PathBuf::from(".."));
        }

        let mut dirs = Vec::new();
        let mut files = Vec::new();

        if let Ok(rd) = std::fs::read_dir(&self.current_dir) {
            for entry in rd.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_dir() {
                    dirs.push(path);
                } else if playlist::is_audio_file(&path) {
                    files.push(path);
                }
            }
        }

        dirs.sort();
        files.sort();

        self.entries.extend(dirs);
        self.entries.extend(files);

        if self.selection >= self.entries.len() {
            self.selection = self.entries.len().saturating_sub(1);
        }
    }

    pub fn enter_dir(&mut self, path: &Path) {
        self.current_dir = path.to_path_buf();
        self.selection = 0;
        self.refresh();
    }

    pub fn go_up(&mut self) {
        if let Some(parent) = self.current_dir.parent() {
            self.current_dir = parent.to_path_buf();
            self.selection = 0;
            self.refresh();
        }
    }
}

fn default_music_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        let music = PathBuf::from(home).join("Music");
        if music.exists() {
            return music;
        }
    }
    PathBuf::from(".")
}

pub struct AppState {
    pub audio: AudioEngine,
    pub playlist: Playlist,
    pub mode: Mode,
    pub browser: BrowserState,
    pub playlist_cursor: usize,
    pub should_quit: bool,
}

impl AppState {
    pub fn new() -> Result<Self> {
        let audio = AudioEngine::new()?;
        Ok(Self {
            audio,
            playlist: Playlist::new(),
            mode: Mode::Playlist,
            browser: BrowserState::new(),
            playlist_cursor: 0,
            should_quit: false,
        })
    }

    pub fn handle_key(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Char('q') => {
                self.should_quit = true;
            }
            KeyCode::Char(' ') => {
                self.audio.toggle_pause();
            }
            KeyCode::Char('n') => {
                self.next_track();
            }
            KeyCode::Char('p') => {
                self.prev_track();
            }
            KeyCode::Char('s') => {
                self.audio.stop();
            }
            KeyCode::Char('r') => {
                let mode = self.playlist.repeat_mode().next();
                self.playlist.set_repeat_mode(mode);
            }
            KeyCode::Char('S') => {
                if self.playlist.is_shuffled() {
                    self.playlist.unshuffle();
                } else {
                    self.playlist.shuffle();
                }
            }
            KeyCode::Char('=') | KeyCode::Char('+') => {
                let v = (self.audio.volume() + 0.05).min(1.0);
                self.audio.set_volume(v);
            }
            KeyCode::Char('-') | KeyCode::Char('_') => {
                let v = (self.audio.volume() - 0.05).max(0.0);
                self.audio.set_volume(v);
            }
            KeyCode::Tab => {
                self.mode = match self.mode {
                    Mode::Playlist => Mode::Browser,
                    Mode::Browser => Mode::Playlist,
                };
            }
            KeyCode::Enter => match self.mode {
                Mode::Playlist => {
                    self.play_track_at_cursor();
                }
                Mode::Browser => {
                    if let Some(path) = self.browser.entries.get(self.browser.selection).cloned() {
                        if path.to_string_lossy() == ".." {
                            self.browser.go_up();
                        } else if path.is_dir() {
                            self.browser.enter_dir(&path);
                        } else {
                            let track = Track::from_path(path.clone());
                            self.playlist.add_track(track);
                            let idx = self.playlist.len() - 1;
                            self.playlist_cursor = idx;
                            self.play_track_at_cursor();
                            self.mode = Mode::Playlist;
                        }
                    }
                }
            },
            KeyCode::Up | KeyCode::Char('k') => match self.mode {
                Mode::Playlist => {
                    if self.playlist_cursor > 0 {
                        self.playlist_cursor -= 1;
                    }
                }
                Mode::Browser => {
                    if self.browser.selection > 0 {
                        self.browser.selection -= 1;
                    }
                }
            },
            KeyCode::Down | KeyCode::Char('j') => match self.mode {
                Mode::Playlist => {
                    if self.playlist_cursor + 1 < self.playlist.len() {
                        self.playlist_cursor += 1;
                    }
                }
                Mode::Browser => {
                    if self.browser.selection + 1 < self.browser.entries.len() {
                        self.browser.selection += 1;
                    }
                }
            },
            KeyCode::Delete | KeyCode::Char('d') => {
                if self.mode == Mode::Playlist && !self.playlist.is_empty() {
                    self.playlist.remove(self.playlist_cursor);
                    if self.playlist_cursor >= self.playlist.len() {
                        self.playlist_cursor = self.playlist.len().saturating_sub(1);
                    }
                }
            }
            KeyCode::Home => {
                if self.mode == Mode::Playlist {
                    self.playlist_cursor = 0;
                } else {
                    self.browser.selection = 0;
                }
            }
            KeyCode::End => {
                if self.mode == Mode::Playlist {
                    self.playlist_cursor = self.playlist.len().saturating_sub(1);
                } else {
                    self.browser.selection = self.browser.entries.len().saturating_sub(1);
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub fn handle_event(&mut self, event: Event) -> Result<()> {
        match event {
            Event::Key(key) => {
                if key.kind == crossterm::event::KeyEventKind::Press {
                    self.handle_key(key.code)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn play_track_at_cursor(&mut self) {
        self.playlist.set_current_index(self.playlist_cursor);
        if let Some(track) = self.playlist.current_track() {
            let _ = self.audio.load_and_play(&track.path.to_string_lossy());
        }
    }

    pub fn next_track(&mut self) {
        if let Some(track) = self.playlist.next() {
            let _ = self.audio.load_and_play(&track.path.to_string_lossy());
            self.playlist_cursor = self.playlist.current_index();
        }
    }

    pub fn prev_track(&mut self) {
        if let Some(track) = self.playlist.prev() {
            let _ = self.audio.load_and_play(&track.path.to_string_lossy());
            self.playlist_cursor = self.playlist.current_index();
        }
    }

    pub fn check_auto_advance(&mut self) {
        if self.audio.is_finished() && self.audio.current_path().is_some() {
            if self.playlist.repeat_mode() == RepeatMode::One {
                self.play_track_at_cursor();
            } else {
                self.next_track();
            }
        }
    }
}
