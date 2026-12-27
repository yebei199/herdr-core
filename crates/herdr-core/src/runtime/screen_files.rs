//! Screens of terminals on their way to disk. The registry writer writes them, each before
//! the registry that follows it, so a record on disk never runs ahead of its screen.
use crate::paths::write_atomic;
use crate::terminals::address;
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

/// Screens waiting for a slow disk may take this much memory: six full default
/// histories. Past it, whoever saves one waits for the disk.
const MAX_WAITING: usize = 32 << 20;

/// What the disk should hold of a terminal.
#[derive(Clone)]
enum Wanted {
    Screen(Arc<[u8]>),
    NoScreen,
    /// The terminal is removed: no screen, and no files put beside it.
    Nothing,
}

impl Wanted {
    fn bytes(&self) -> usize {
        if let Wanted::Screen(bytes) = self { bytes.len() } else { 0 }
    }
}

/// One entry per terminal: a newer one replaces what is not on disk yet.
#[derive(Default)]
struct Waiting {
    wanted: BTreeMap<u32, (u64, Wanted)>,
    last: u64,
}

pub(crate) struct ScreenFiles {
    state: PathBuf,
    waiting: Mutex<Waiting>,
    /// Held while writing, so files change in the order they were asked for.
    writing: Mutex<()>,
}

impl ScreenFiles {
    pub fn new(state: PathBuf) -> Self {
        Self { state, waiting: Default::default(), writing: Default::default() }
    }

    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn path(&self, id: u32) -> PathBuf {
        self.state.join("screens").join(format!("{}.snap", address(id)))
    }

    /// Returns how many bytes wait now.
    fn want(&self, id: u32, wanted: Wanted) -> usize {
        let mut waiting = self.waiting();
        waiting.last += 1;
        let turn = waiting.last;
        waiting.wanted.insert(id, (turn, wanted));
        waiting.wanted.values().map(|(_, wanted)| wanted.bytes()).sum()
    }

    /// Like `forget` and `remove`: call with the core lock held and save the registry after it.
    pub fn save(&self, id: u32, screen: Vec<u8>) {
        if self.want(id, Wanted::Screen(screen.into())) > MAX_WAITING {
            self.write();
        }
    }

    pub fn forget(&self, id: u32) {
        self.want(id, Wanted::NoScreen);
    }

    /// Also removes the files put beside the terminal.
    pub fn remove(&self, id: u32) {
        self.want(id, Wanted::Nothing);
    }

    /// The last saved screen, on disk yet or not.
    pub fn read(&self, id: u32) -> Option<Vec<u8>> {
        let waiting = self.waiting().wanted.get(&id).map(|(_, wanted)| wanted.clone());
        match waiting {
            Some(Wanted::Screen(bytes)) => Some(bytes.to_vec()),
            Some(Wanted::NoScreen | Wanted::Nothing) => None,
            None => std::fs::read(self.path(id)).ok(),
        }
    }

    /// Writes what waits now, not what comes meanwhile. Waits for the disk.
    pub fn write(&self) {
        let _writing = self.writing.lock().unwrap_or_else(|p| p.into_inner());
        let until = self.waiting().last;
        loop {
            let oldest = {
                let waiting = self.waiting();
                let oldest =
                    waiting.wanted.iter().filter(|(_, (turn, _))| *turn <= until).min_by_key(|(_, (turn, _))| *turn);
                oldest.map(|(id, (turn, wanted))| (*id, *turn, wanted.clone()))
            };
            let Some((id, turn, wanted)) = oldest else { return };
            self.apply(id, &wanted);
            // Readers got it from memory until now; a newer one stays for its own turn.
            let mut waiting = self.waiting();
            if waiting.wanted.get(&id).is_some_and(|(now, _)| *now == turn) {
                waiting.wanted.remove(&id);
            }
        }
    }

    fn apply(&self, id: u32, wanted: &Wanted) {
        let path = self.path(id);
        if let Wanted::Screen(bytes) = wanted {
            if let Err(e) = write_atomic(&path, bytes) {
                let _ = writeln!(io::stderr(), "core: cannot save screen of {}: {e}", address(id));
            }
            return;
        }
        let _ = std::fs::remove_file(path);
        if let Wanted::Nothing = wanted {
            let _ = std::fs::remove_dir_all(crate::put::dir(&self.state, id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screens_past_the_memory_limit_are_written_by_whoever_saves_them() {
        let state = crate::test_tmp().join(format!("hc-screens-{}", crate::platform::random_hex()));
        std::fs::create_dir_all(state.join("screens")).unwrap();
        let files = ScreenFiles::new(state.clone());
        let waiting = |files: &ScreenFiles| files.waiting().wanted.len();
        files.save(1, vec![1; MAX_WAITING / 2]);
        files.save(2, vec![2; MAX_WAITING / 2]);
        assert_eq!((waiting(&files), files.path(1).exists()), (2, false));
        files.save(3, vec![3]);
        let written = (waiting(&files), files.path(1).exists(), files.read(3));
        std::fs::remove_dir_all(state).unwrap();
        assert_eq!(written, (0, true, Some(vec![3])));
    }
}
