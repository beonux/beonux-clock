// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The next ring, kept by systemd, so that it comes while no window is open.
//!
//! It is one timer in the session of the person. After each change of the book
//! the old one is taken away and a new one takes its place.

use std::io::Result;
use std::process::{Command, Stdio};

use crate::system::Places;

/// How the name of each timer begins; the second of its ring follows.
pub const UNIT: &str = "beonux-clock-next";
/// The program that rings.
pub const RINGER: &str = "beonux-clock-window";

fn words(line: &str) -> Vec<String> {
    line.split(' ').map(str::to_owned).collect()
}

/// The commands that plan a ring at the second `next`, each as its words.
/// Without one the old plan is only taken away.
///
/// ```
/// let commands = beonux_clock::plan::commands(Some(1_798_704_000));
/// assert_eq!(commands.len(), 2);
/// assert!(commands[1].contains(&"--on-calendar=@1798704000".to_owned()));
/// ```
pub fn commands(next: Option<i64>) -> Vec<Vec<String>> {
    // Only timers: the service is the program that rings, and it may be this one.
    let away = words(&format!("systemctl --user --quiet stop {UNIT}-*.timer"));
    let ring = next.map(|next| {
        words(&format!(
            "systemd-run --user --quiet --collect --unit={UNIT}-{next} --on-calendar=@{next} \
             --timer-property=AccuracySec=100ms {RINGER} --ring"
        ))
    });
    std::iter::once(away).chain(ring).collect()
}

/// Run a command, and say whether it did its work.
///
/// # Errors
///
/// When the program is not there.
pub fn run(command: &[String]) -> Result<bool> {
    let mut program = Command::new(command.first().map_or("", String::as_str));
    let silent = program
        .args(command.iter().skip(1))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    Ok(silent.status()?.success())
}

/// Plan the next ring of the book. `run` runs one command.
///
/// # Errors
///
/// When the book cannot be read, or nobody can keep the plan.
pub fn plan(
    places: &Places,
    now: i64,
    run: &mut dyn FnMut(&[String]) -> Result<bool>,
) -> Result<()> {
    let next = places.book()?.next(now, &places.home_zone());
    let mut is_kept = true;
    for command in commands(next) {
        is_kept = run(&command)?;
    }
    if next.is_some() && !is_kept {
        return Err(std::io::Error::other("systemd did not keep the next ring"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::tests::Folder;

    /// Thursday, 31 December 2026, 08:12 in London.
    const NOW: i64 = 1_798_704_720_000;

    #[test]
    fn the_next_ring_takes_the_place_of_the_old_one() {
        let folder = Folder::new("plan");
        let places = folder.places();
        let mut seen = Vec::new();
        let mut note = |command: &[String]| {
            seen.push(command.join(" "));
            Ok(true)
        };
        plan(&places, NOW, &mut note).unwrap();
        let mut book = places.book().unwrap();
        book.add_timer(300, "Tea", NOW).unwrap();
        places.keep(&book).unwrap();
        plan(&places, NOW, &mut note).unwrap();
        let away = "systemctl --user --quiet stop beonux-clock-next-*.timer";
        let ring = "systemd-run --user --quiet --collect --unit=beonux-clock-next-1798705020 --on-calendar=@1798705020 --timer-property=AccuracySec=100ms beonux-clock-window --ring";
        assert_eq!(seen, [away, away, ring]);
    }

    #[test]
    fn a_ring_never_stops_itself_when_it_plans_the_next() {
        let unit = |moment: i64| format!("--unit={UNIT}-{moment}");
        let commands = commands(Some(1_798_705_020));
        assert!(!commands[0].iter().any(|word| word.contains("service")));
        assert!(commands[1].contains(&unit(1_798_705_020)));
        assert!(!commands[1].contains(&unit(1_798_704_720)));
    }

    #[test]
    fn a_plan_that_nobody_keeps_is_told() {
        let folder = Folder::new("unplanned");
        let places = folder.places();
        let mut fails = |_: &[String]| Ok(false);
        // There was no old timer to take away: nothing is wrong.
        plan(&places, NOW, &mut fails).unwrap();
        let mut book = places.book().unwrap();
        book.add_timer(300, "Tea", NOW).unwrap();
        places.keep(&book).unwrap();
        let error = plan(&places, NOW, &mut fails).unwrap_err();
        assert_eq!(error.to_string(), "systemd did not keep the next ring");
        plan(&places, NOW, &mut |_| {
            Err(std::io::ErrorKind::NotFound.into())
        })
        .unwrap_err();
        std::fs::write(&places.book, "").unwrap();
        std::fs::remove_file(&places.book).unwrap();
        std::fs::create_dir(&places.book).unwrap();
        plan(&places, NOW, &mut fails).unwrap_err();
    }

    #[test]
    fn a_command_says_how_it_went() {
        let words = |line: &str| super::words(line);
        assert!(run(&words("true")).unwrap() && !run(&words("false")).unwrap());
        run(&words("/no/such/program")).unwrap_err();
        run(&[]).unwrap_err();
    }
}
