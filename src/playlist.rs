use crate::util::file_name;
use std::path::PathBuf;

pub struct Entry {
    pub path: PathBuf,
    pub name: String,
}

#[derive(Default)]
pub struct Playlist {
    pub items: Vec<Entry>,
    pub current: Option<usize>,
}

impl Playlist {
    pub fn add(&mut self, paths: Vec<PathBuf>) {
        for path in paths {
            let name = file_name(&path);
            self.items.push(Entry { path, name });
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.current = None;
    }

    pub fn remove(&mut self, idx: usize) {
        if idx >= self.items.len() {
            return;
        }
        self.items.remove(idx);
        self.current = match self.current {
            Some(c) if c == idx => None,
            Some(c) if c > idx => Some(c - 1),
            other => other,
        };
    }

    pub fn path_at(&self, idx: usize) -> Option<PathBuf> {
        self.items.get(idx).map(|e| e.path.clone())
    }

    pub fn next_index(&self) -> Option<usize> {
        match self.current {
            Some(c) if c + 1 < self.items.len() => Some(c + 1),
            None if !self.items.is_empty() => Some(0),
            _ => None,
        }
    }

    pub fn prev_index(&self) -> Option<usize> {
        match self.current {
            Some(c) if c > 0 => Some(c - 1),
            _ => None,
        }
    }
}
