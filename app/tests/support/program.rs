// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The program itself, with a systemd that only writes down what it was asked.

use std::cell::RefCell;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

use beonux_clock::book::Book;
use beonux_clock::system::{now, Places};

use super::stage::until;

fn put(folder: &Path, name: &str, end: u8) {
    let log = folder.join("log");
    let file = folder.join(name);
    std::fs::write(
        &file,
        format!(
            "#!/bin/sh\necho {name} \"$@\" >> '{}'\nexit {end}\n",
            log.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
}

/// It says what it understands, and stops at what it does not.
fn knows_its_options(command: &dyn Fn(&[&str]) -> Command) {
    let told = command(&["--help"]).output().unwrap();
    let help = String::from_utf8(told.stdout).unwrap();
    assert!(help.contains("--page=PAGE"), "{help}");
    assert!(help.contains("--ring"), "{help}");
    assert_eq!(command(&["--rign"]).status().unwrap().code(), Some(1));
}

pub fn run() {
    let folder = std::env::temp_dir().join(format!("beonux-clock-app-{}-run", std::process::id()));
    std::fs::create_dir_all(folder.join("bin")).unwrap();
    // This systemd does not keep what it is asked for.
    for (name, end) in [("systemctl", 0), ("systemd-run", 1), ("pw-play", 0)] {
        put(&folder.join("bin"), name, end);
    }
    let state = folder.join("state");
    let command = |words: &[&str]| {
        let path = std::env::join_paths([folder.join("bin"), "/usr/bin".into()]).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_beonux-clock-window"));
        command
            .args(words)
            .env("PATH", path)
            .env("XDG_STATE_HOME", &state)
            .env("LANG", "fr_FR.UTF-8");
        command.env("TZ", "Europe/London").stdin(Stdio::null());
        command
    };
    knows_its_options(&command);
    let places = Places::new(|name| (name == "XDG_STATE_HOME").then(|| state.clone().into()));
    let mut book = Book::default();
    book.add_timer(1, "Tea", now()).unwrap();
    book.add_timer(3600, "Bread", now()).unwrap();
    places.keep(&book).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let told = folder.join("told");
    let mut first = command(&["--page=alarms"]);
    let mut first = first
        .stderr(std::fs::File::create(&told).unwrap())
        .spawn()
        .unwrap();
    let log = || std::fs::read_to_string(folder.join("bin/log")).unwrap_or_default();
    until("it rings", || {
        log().contains("pw-play --media-role=Notification")
    });
    until("it plans", || {
        log().contains("systemctl --user --quiet stop beonux-clock-next-*.timer")
    });
    until("it says what went wrong", || {
        std::fs::read_to_string(&told).unwrap().contains("systemd")
    });
    assert!(log().contains("chimes.wav"), "{}", log());
    // The second one hands its words over, and ends.
    assert!(command(&["--ring"]).status().unwrap().success());
    assert!(first.try_wait().unwrap().is_none(), "the first one goes on");
    // The desktop asks a program to end so.
    let end = Command::new("kill")
        .arg(first.id().to_string())
        .status()
        .unwrap();
    assert!(end.success());
    first.wait().unwrap();
    // Nothing rings and no window is open, so there is nothing to stay for.
    let idle = RefCell::new(command(&["--ring"]).spawn().unwrap());
    until("it ends by itself", || {
        idle.borrow_mut().try_wait().unwrap().is_some()
    });
    std::fs::remove_dir_all(folder).unwrap();
}
