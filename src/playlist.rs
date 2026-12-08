use rand::seq::SliceRandom;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const AUDIO_EXTENSIONS: &[&str] = &["mp3", "wav", "flac", "ogg", "m4a", "aac", "wma", "aiff"];

#[derive(Clone)]
pub struct Track {
    pub path: PathBuf,
    pub title: String,
}

impl Track {
    pub fn from_path(path: PathBuf) -> Self {
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Unknown")
            .to_string();
        Self { path, title }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum RepeatMode {
    None,
    One,
    All,
}

impl RepeatMode {
    pub fn next(self) -> Self {
        match self {
            RepeatMode::None => RepeatMode::One,
            RepeatMode::One => RepeatMode::All,
            RepeatMode::All => RepeatMode::None,
        }
    }
}

pub struct Playlist {
    tracks: Vec<Track>,
    current_index: usize,
    repeat_mode: RepeatMode,
    shuffled_indices: Vec<usize>,
    is_shuffled: bool,
}

impl Playlist {
    pub fn new() -> Self {
        Self {
            tracks: Vec::new(),
            current_index: 0,
            repeat_mode: RepeatMode::None,
            shuffled_indices: Vec::new(),
            is_shuffled: false,
        }
    }

    pub fn add_track(&mut self, track: Track) {
        if self.is_shuffled {
            self.shuffled_indices.push(self.tracks.len());
        }
        self.tracks.push(track);
    }

    pub fn remove(&mut self, index: usize) {
        if index >= self.tracks.len() {
            return;
        }
        self.tracks.remove(index);
        if self.is_shuffled {
            self.shuffled_indices.retain(|&i| i != index);
            for i in &mut self.shuffled_indices {
                if *i > index {
                    *i -= 1;
                }
            }
        }
        if self.current_index >= self.tracks.len() {
            self.current_index = if self.tracks.is_empty() {
                0
            } else {
                self.tracks.len() - 1
            };
        } else if index < self.current_index {
            self.current_index -= 1;
        }
    }

    pub fn current_track(&self) -> Option<&Track> {
        self.tracks.get(self.current_index)
    }

    pub fn current_index(&self) -> usize {
        self.current_index
    }

    pub fn set_current_index(&mut self, index: usize) {
        if index < self.tracks.len() {
            self.current_index = index;
        }
    }

    /// Playback order: shuffled order when shuffle is enabled, otherwise
    /// the insertion order.
    fn order(&self) -> Vec<usize> {
        if self.is_shuffled && !self.shuffled_indices.is_empty() {
            self.shuffled_indices.clone()
        } else {
            (0..self.tracks.len()).collect()
        }
    }

    fn position_in_order(&self, order: &[usize]) -> usize {
        order
            .iter()
            .position(|&i| i == self.current_index)
            .unwrap_or(0)
    }

    pub fn next(&mut self) -> Option<&Track> {
        if self.tracks.is_empty() {
            return None;
        }
        let order = self.order();
        let pos = self.position_in_order(&order);
        if pos + 1 < order.len() {
            self.current_index = order[pos + 1];
        } else if self.repeat_mode == RepeatMode::All {
            self.current_index = order[0];
        } else {
            return None;
        }
        self.current_track()
    }

    pub fn prev(&mut self) -> Option<&Track> {
        if self.tracks.is_empty() {
            return None;
        }
        let order = self.order();
        let pos = self.position_in_order(&order);
        if pos > 0 {
            self.current_index = order[pos - 1];
        } else if self.repeat_mode == RepeatMode::All {
            self.current_index = order[order.len() - 1];
        } else {
            return None;
        }
        self.current_track()
    }

    pub fn shuffle(&mut self) {
        if self.tracks.is_empty() {
            return;
        }
        let mut indices: Vec<usize> = (0..self.tracks.len()).collect();
        indices.shuffle(&mut rand::thread_rng());
        let cur_pos = self.position_in_order(&indices);
        indices.swap(0, cur_pos);
        self.shuffled_indices = indices;
        self.is_shuffled = true;
    }

    pub fn unshuffle(&mut self) {
        self.is_shuffled = false;
        self.shuffled_indices.clear();
    }

    pub fn is_shuffled(&self) -> bool {
        self.is_shuffled
    }

    pub fn repeat_mode(&self) -> RepeatMode {
        self.repeat_mode
    }

    pub fn set_repeat_mode(&mut self, mode: RepeatMode) {
        self.repeat_mode = mode;
    }

    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    pub fn display_indices(&self) -> Vec<usize> {
        if self.is_shuffled && !self.shuffled_indices.is_empty() {
            self.shuffled_indices.clone()
        } else {
            (0..self.tracks.len()).collect()
        }
    }

    pub fn display_position(&self, actual_index: usize) -> Option<usize> {
        self.display_indices()
            .iter()
            .position(|&i| i == actual_index)
    }
}

#[allow(dead_code)]
pub fn scan_directory(path: &Path) -> Vec<Track> {
    let mut tracks = Vec::new();
    for entry in WalkDir::new(path)
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if path.is_file() {
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if AUDIO_EXTENSIONS.contains(&ext.to_lowercase().as_str()) {
                    tracks.push(Track::from_path(path.to_path_buf()));
                }
            }
        }
    }
    tracks
}

pub fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| AUDIO_EXTENSIONS.contains(&e.to_lowercase().as_str()))
}
