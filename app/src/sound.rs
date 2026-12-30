// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! What is heard when it rings. A small program that every desktop has plays a
//! file, round after round, until somebody stops it.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

use beonux_clock::tone::{wave, SOUNDS};

/// So many rounds of three seconds are ten minutes. After that it is quiet, and the card stays.
pub const ROUNDS: u32 = 200;
/// So often it looks whether a round is over.
const OFTEN: Duration = Duration::from_millis(20);

/// Something that sounds. It is quiet when this is dropped.
#[derive(Debug)]
pub struct Sound {
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<u32>>,
}

impl Sound {
    /// Play `name` so many times with this command.
    #[must_use]
    pub fn new(player: &[String], folder: &Path, name: &str, rounds: u32) -> Self {
        let (stop, stopped) = channel::<()>();
        let (player, folder, name) = (player.to_vec(), folder.to_owned(), name.to_owned());
        let thread = std::thread::spawn(move || {
            let mut played = 0;
            let file = written(&folder, &name);
            while played < rounds {
                let Some(mut child) = begun(&player, file.as_deref()) else {
                    break;
                };
                // Waiting also hears that nobody wants it any more.
                while child.try_wait().is_ok_and(|end| end.is_none()) {
                    if stopped.recv_timeout(OFTEN) != Err(RecvTimeoutError::Timeout) {
                        let _ = child.kill();
                        let _ = child.wait();
                        return played;
                    }
                }
                played += 1;
            }
            played
        });
        Self {
            stop: Some(stop),
            thread: Some(thread),
        }
    }

    /// Wait until it is over, and say how many rounds were heard to their end.
    pub fn end(mut self) -> u32 {
        self.thread
            .take()
            .and_then(|thread| thread.join().ok())
            .unwrap_or_default()
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        // The thread hears that the other end is gone.
        self.stop.take();
        self.thread.take().map(JoinHandle::join);
    }
}

/// The file with this sound. It is written once in a session.
fn written(folder: &Path, name: &str) -> Option<PathBuf> {
    let name = SOUNDS
        .iter()
        .find(|sound| **sound == name)
        .unwrap_or(&SOUNDS[0]);
    let file = folder.join(name).with_extension("wav");
    if !file.is_file() {
        std::fs::create_dir_all(folder).ok()?;
        let new = file.with_extension("new");
        std::fs::write(&new, wave(name)).ok()?;
        std::fs::rename(&new, &file).ok()?;
    }
    Some(file)
}

fn begun(player: &[String], file: Option<&Path>) -> Option<Child> {
    let (program, words) = player.split_first()?;
    let mut command = Command::new(program);
    let silent = command.args(words).arg(file?);
    let silent = silent
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    silent.spawn().ok()
}
