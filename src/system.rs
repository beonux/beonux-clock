// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The clock of this computer: its time, its zones, and where the clock keeps
//! what it remembers.

use std::ffi::OsString;
use std::fs;
use std::io::{ErrorKind, Read, Result, Write};
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::book::Book;
use crate::city::{self, is_zone, City};
use crate::zone::Zone;

/// The largest file that is read. A zone has 4 kB, and 99 of everything 30 kB.
const LARGEST: u64 = 1 << 20;

/// Where things are on this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    /// The file of the zone in which the computer is.
    pub home: PathBuf,
    /// The folder with a file for each zone.
    pub zones: PathBuf,
    /// What the clock remembers.
    pub book: PathBuf,
    /// The folder with the sockets of the programs that listen.
    pub listeners: PathBuf,
    /// What rings now, for the lock screen. It is there only while something rings.
    pub ringing: PathBuf,
}

impl Places {
    /// The usual places. `value` gives a variable of the environment.
    pub fn new(value: impl Fn(&str) -> Option<OsString>) -> Self {
        let folder = |name: &str| {
            value(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
        };
        let person = folder("HOME").unwrap_or_else(|| "/".into());
        let state = folder("XDG_STATE_HOME").unwrap_or_else(|| person.join(".local/state"));
        // Without a folder of the session nobody can listen, and everything else works.
        let session = folder("XDG_RUNTIME_DIR").unwrap_or_else(|| state.clone());
        let zones = folder("TZDIR").unwrap_or_else(|| "/usr/share/zoneinfo".into());
        let home = value("TZ").and_then(|name| named(&zones, name));
        Self {
            home: home.unwrap_or_else(|| "/etc/localtime".into()),
            zones,
            book: state.join("beonux-clock/clock.txt"),
            listeners: session.join("beonux-clock/listeners"),
            ringing: session.join("beonux-clock-ringing.json"),
        }
    }

    /// The zone in which the computer is, and universal time when that is not known.
    pub fn home_zone(&self) -> Zone {
        zone_in(&self.home).unwrap_or_else(Zone::universal)
    }

    /// The city that the zone of this computer is named after, if it has one.
    pub fn home_city(&self) -> Option<City> {
        let zones = self.zones.canonicalize().ok()?;
        let home = self.home.canonicalize().ok()?;
        let name = home.strip_prefix(zones).ok()?.to_string_lossy();
        let all = self.all_cities();
        all.into_iter().find(|city| city.zone == name)
    }

    /// The zone with this name.
    pub fn zone(&self, name: &str) -> Option<Zone> {
        is_zone(name).then(|| zone_in(&self.zones.join(name)))?
    }

    /// Every city of this computer.
    pub fn all_cities(&self) -> Vec<City> {
        let table = read(&self.zones.join("zone.tab")).unwrap_or_default();
        city::read(&String::from_utf8_lossy(&table))
    }

    /// The cities of the book with their zones. One that this computer does not know is left out.
    pub fn cities(&self, book: &Book) -> Vec<(City, Zone)> {
        let all = self.all_cities();
        let known = |name: &String| {
            Some((
                all.iter().find(|city| city.zone == *name)?.clone(),
                self.zone(name)?,
            ))
        };
        book.cities.iter().filter_map(known).collect()
    }

    /// What the clock remembers. At the first start that is nothing.
    ///
    /// # Errors
    ///
    /// When the file is there and cannot be read, so that nobody writes over it.
    pub fn book(&self) -> Result<Book> {
        match read(&self.book) {
            Ok(bytes) => Ok(Book::read(&String::from_utf8_lossy(&bytes))),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Book::default()),
            Err(error) => Err(error),
        }
    }

    /// Keep the book, whole or not at all, and tell everybody who listens.
    ///
    /// # Errors
    ///
    /// When it cannot be written. Then the old one is still there.
    pub fn keep(&self, book: &Book) -> Result<()> {
        write(&self.book, &book.text())?;
        self.tell();
        Ok(())
    }

    /// Tell the lock screen what rings, with the time on the card. A name stays private, as everybody can read a lock
    /// screen.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn show_ringing(&self, is_timer: bool, time: &str) -> Result<()> {
        let kind = if is_timer { "timer" } else { "alarm" };
        let text = format!("{{\"kind\":\"{kind}\",\"time\":\"{time}\"}}\n");
        write(&self.ringing, &text)
    }

    /// Nothing rings any more.
    pub fn hide_ringing(&self) {
        // Most of the time there is none.
        let _ = fs::remove_file(&self.ringing);
    }

    /// Wake everybody who listens.
    fn tell(&self) {
        let voice = UnixDatagram::unbound();
        voice.iter().for_each(|voice| self.tell_with(voice));
    }

    fn tell_with(&self, voice: &UnixDatagram) {
        // Somebody with a full letter box wakes up anyway, so nobody waits for it.
        let _ = voice.set_nonblocking(true);
        let there = fs::read_dir(&self.listeners);
        let there = there.into_iter().flatten().flatten();
        // Nothing but a socket is ever removed.
        let is_socket = |file: &fs::DirEntry| file.file_type().is_ok_and(|kind| kind.is_socket());
        for listener in there.filter(is_socket).map(|file| file.path()) {
            let sent = voice.send_to(b"!", &listener);
            // Whoever had this one has gone away.
            if sent.is_err_and(|error| error.kind() == ErrorKind::ConnectionRefused) {
                let _ = fs::remove_file(&listener);
            }
        }
    }
}

/// The file of the zone that `TZ` names, such as `:Europe/London`.
fn named(zones: &Path, name: OsString) -> Option<PathBuf> {
    let name = name.into_string().ok()?;
    let name = name.trim_start_matches(':');
    is_zone(name).then(|| zones.join(name))
}

/// Write a file whole or not at all, for this person only.
fn write(path: &Path, text: &str) -> Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(Path::new("/")))?;
    let new = path.with_extension("new");
    // Nobody else on the computer needs to know when a person gets up.
    let mut only_mine = fs::OpenOptions::new();
    only_mine
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600);
    let mut file = only_mine.open(&new)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(&new, path)
}

fn read(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let size = fs::File::open(path)?
        .take(LARGEST + 1)
        .read_to_end(&mut bytes)?;
    // Half a file must never take the place of the whole one.
    if size as u64 > LARGEST {
        return Err(std::io::Error::other("the file is too large"));
    }
    Ok(bytes)
}

fn zone_in(path: &Path) -> Option<Zone> {
    Zone::read(&read(path).ok()?)
}

/// What time it is, in milliseconds since 1970.
pub fn now() -> i64 {
    let passed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(passed.as_millis()).unwrap_or(i64::MAX)
}

/// Hears when the book has changed.
#[derive(Debug)]
pub struct Listener {
    socket: UnixDatagram,
    place: PathBuf,
}

impl Listener {
    /// Begin to listen.
    ///
    /// # Errors
    ///
    /// When the folder of the session cannot be written.
    pub fn new(places: &Places) -> Result<Self> {
        fs::create_dir_all(&places.listeners)?;
        let place = places.listeners.join(std::process::id().to_string());
        // Another program had this number once and was stopped.
        let _ = fs::remove_file(&place);
        let socket = UnixDatagram::bind(&place)?;
        Ok(Self { socket, place })
    }

    /// Wait until the book has changed, but not longer than `most`.
    pub fn wait(&self, most: Duration) {
        let most = most.max(Duration::from_millis(1));
        let _ = self.socket.set_read_timeout(Some(most));
        let _ = self.socket.recv(&mut [0]);
        // Several changes at once are one.
        let _ = self.socket.set_nonblocking(true);
        while self.socket.recv(&mut [0]).is_ok() {}
        let _ = self.socket.set_nonblocking(false);
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.place);
    }
}

#[cfg(test)]
pub(crate) mod tests;
