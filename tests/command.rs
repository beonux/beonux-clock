// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The command as other programs use it.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use beonux_clock::book::Book;
use beonux_clock::system::{now, Places};

/// A program that writes its words down, in place of the one of systemd.
fn stand_in(person: &Person, name: &str, is_fine: bool) {
    let end = if is_fine { "exit 0" } else { "exit 1" };
    let file = person.0.join(name);
    let log = person.0.join("log");
    let text = format!(
        "#!/bin/sh\necho {name} \"$@\" >> {}\n{end}\n",
        log.display()
    );
    fs::write(&file, text).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn the_command_plans_the_next_ring() {
    let person = Person::new("plan");
    let places = person.places();
    let mut book = Book::default();
    book.add_timer(300, "Tea", now()).unwrap();
    places.keep(&book).unwrap();
    stand_in(&person, "systemctl", true);
    stand_in(&person, "systemd-run", true);
    let path = std::env::join_paths([person.0.clone(), "/usr/bin".into()]).unwrap();
    let plan = |person: &Person| {
        person
            .command(&["plan"])
            .env("PATH", &path)
            .output()
            .unwrap()
    };
    assert!(plan(&person).status.success());
    let log = fs::read_to_string(person.0.join("log")).unwrap();
    assert!(log.starts_with("systemctl --user") && log.contains("beonux-clock-window --ring"));
    stand_in(&person, "systemd-run", false);
    let failed = plan(&person);
    assert_eq!(failed.status.code(), Some(1));
    assert!(failed.stderr.ends_with(b"did not keep the next ring\n"));
}

/// A person without anything but the folders of this test.
struct Person(PathBuf);

impl Person {
    fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("beonux-clock-{}-{name}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    fn places(&self) -> Places {
        let folder = self.0.clone();
        Places::new(move |name| name.starts_with("XDG").then(|| folder.clone().into()))
    }

    fn command(&self, words: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_beonux-clock"));
        command.args(words).env("TZ", "Europe/London");
        command
            .env("XDG_STATE_HOME", &self.0)
            .env("XDG_RUNTIME_DIR", &self.0);
        command
    }

    fn output(&self, words: &[&str]) -> Output {
        self.command(words).output().unwrap()
    }
}

impl Drop for Person {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn the_command_says_what_it_can_do() {
    let person = Person::new("help");
    for words in [["--help"], ["-h"]] {
        let help = person.output(&words);
        assert!(help.status.success() && help.stdout.starts_with(b"The Clock of Beonux"));
    }
    let version = person.output(&["--version"]).stdout;
    assert_eq!(
        version,
        format!("beonux-clock {}\n", env!("CARGO_PKG_VERSION")).as_bytes()
    );
    for wrong in [
        &[][..],
        &["status"],
        &["status", "--json", "now"],
        &["ring"],
    ] {
        let output = person.output(wrong);
        assert_eq!(
            (output.status.code(), output.stdout.len()),
            (Some(2), 0),
            "{wrong:?}"
        );
        assert!(output.stderr.starts_with(b"The Clock of Beonux"));
    }
}

#[test]
fn the_state_is_one_line() {
    let person = Person::new("json");
    let empty = String::from_utf8(person.output(&["status", "--json"]).stdout).unwrap();
    assert!(empty.contains("\"next_alarm\":null,\"timers\":[]") && empty.lines().count() == 1);
    let mut book = Book::default();
    book.add_city("Asia/Tokyo");
    book.add_timer(600, "Tea", now()).unwrap();
    person.places().keep(&book).unwrap();
    let full = String::from_utf8(person.output(&["status", "--json"]).stdout).unwrap();
    assert!(
        full.contains("\"city\":\"Tokyo\"") && full.contains("\"name\":\"Tea\",\"state\":\"runs\""),
        "{full}"
    );
    // A folder in the place of the file.
    fs::remove_file(person.places().book).unwrap();
    fs::create_dir(person.places().book).unwrap();
    for how in ["--json", "--follow"] {
        let broken = person.output(&["status", how]);
        assert_eq!(broken.status.code(), Some(1));
        assert!(broken.stderr.starts_with(b"beonux-clock: "));
    }
    // A session without a folder that can be written has nobody who could listen.
    let mut alone = person.command(&["status", "--follow"]);
    let alone = alone.env("XDG_RUNTIME_DIR", "/proc").output().unwrap();
    assert_eq!((alone.status.code(), alone.stdout.len()), (Some(1), 0));
}

#[test]
fn whoever_follows_hears_each_change_once() {
    let person = Person::new("follow");
    let mut child = person
        .command(&["status", "--follow"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut next = || lines.next().unwrap().unwrap();
    assert!(next().contains("\"timers\":[]"));
    let (places, mut book) = (person.places(), Book::default());
    // This changes nothing that anybody can see, so no line comes for it.
    places.keep(&book).unwrap();
    book.add_timer(1, "Egg", now()).unwrap();
    places.keep(&book).unwrap();
    assert!(next().contains("\"name\":\"Egg\",\"state\":\"runs\""));
    // Nobody tells it that the time is over.
    assert!(next().contains("\"name\":\"Egg\",\"state\":\"over\""));
    drop(next);
    drop(lines);
    book.remove(1);
    places.keep(&book).unwrap();
    assert!(
        child.wait().unwrap().success(),
        "it ends when nobody reads any more"
    );
}
