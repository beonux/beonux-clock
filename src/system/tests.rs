// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;
use std::os::unix::ffi::OsStringExt;

/// A folder of its own for each test, which goes away with it.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("beonux-clock-{}-{name}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    pub fn places(&self) -> Places {
        Places {
            home: "/usr/share/zoneinfo/Europe/London".into(),
            zones: "/usr/share/zoneinfo".into(),
            book: self.0.join("state/clock.txt"),
            listeners: self.0.join("session"),
            ringing: self.0.join("session/ringing.json"),
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn the_places_come_from_the_environment() {
    let from = |pairs: &'static [(&'static str, &'static str)]| {
        Places::new(move |name| {
            pairs
                .iter()
                .find(|pair| pair.0 == name)
                .map(|pair| pair.1.into())
        })
    };
    let usual = from(&[("HOME", "/home/a"), ("XDG_RUNTIME_DIR", "/run/a")]);
    assert_eq!(
        usual.book,
        Path::new("/home/a/.local/state/beonux-clock/clock.txt")
    );
    assert_eq!(usual.listeners, Path::new("/run/a/beonux-clock/listeners"));
    assert_eq!(usual.ringing, Path::new("/run/a/beonux-clock-ringing.json"));
    assert_eq!(
        (usual.home.to_str(), usual.zones.to_str()),
        (Some("/etc/localtime"), Some("/usr/share/zoneinfo"))
    );
    let own = from(&[
        ("XDG_STATE_HOME", "/state"),
        ("TZDIR", "/zones"),
        ("TZ", ":Asia/Tokyo"),
    ]);
    assert_eq!(own.book, Path::new("/state/beonux-clock/clock.txt"));
    assert_eq!(own.listeners, Path::new("/state/beonux-clock/listeners"));
    assert_eq!(own.home, Path::new("/zones/Asia/Tokyo"));
    // A name that is no text names no zone either.
    let broken = |name: &str| (name == "TZ").then(|| OsString::from_vec(vec![b'A', 0xff]));
    assert_eq!(Places::new(broken).home, Path::new("/etc/localtime"));
    let odd = from(&[("HOME", "here"), ("TZ", "../../etc/passwd")]);
    assert_eq!(
        (odd.book.is_absolute(), odd.home.to_str()),
        (true, Some("/etc/localtime"))
    );
}

#[test]
fn a_zone_that_is_not_there_is_universal_time() {
    let folder = Folder::new("zone");
    let mut places = folder.places();
    assert_ne!(places.home_zone(), Zone::universal());
    places.home = folder.0.join("nowhere");
    assert_eq!(places.home_zone(), Zone::universal());
    assert!(places.zone("../zoneinfo/UTC").is_none() && places.zone("Europe/Nowhere").is_none());
    let mut book = Book::default();
    for zone in ["Asia/Tokyo", "Europe/Nowhere"] {
        book.add_city(zone);
    }
    let cities = places.cities(&book);
    assert_eq!((cities.len(), cities[0].0.country.as_str()), (1, "JP"));
    // In the list, but its own file is missing.
    fs::write(
        folder.0.join("zone.tab"),
        "JP\t+353916+1394441\tAsia/Tokyo\n",
    )
    .unwrap();
    places.zones = folder.0.clone();
    assert!(places.cities(&book).is_empty());
}

#[test]
fn the_book_is_kept_whole() {
    let folder = Folder::new("keep");
    let places = folder.places();
    let mut book = places.book().unwrap();
    assert_eq!(book, Book::default(), "the first start");
    book.add_alarm(420, "Get up").unwrap();
    places.keep(&book).unwrap();
    assert_eq!(places.book().unwrap(), book);
    // A folder in the place of the file can be neither read nor replaced.
    fs::remove_file(&places.book).unwrap();
    fs::create_dir_all(places.book.join("x")).unwrap();
    assert!(places.book().is_err() && places.keep(&book).is_err());
    let blocked = Places {
        book: folder.0.join("state/clock.txt/x/y"),
        ..places.clone()
    };
    fs::write(folder.0.join("state/clock.txt/x/y"), "").unwrap();
    let blocked = Places {
        book: blocked.book.join("z/clock.txt"),
        ..blocked
    };
    assert!(blocked.keep(&book).is_err());
}

#[test]
fn nobody_else_can_read_when_a_person_gets_up() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new("private");
    let places = folder.places();
    places.keep(&Book::default()).unwrap();
    let mode = fs::metadata(&places.book).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn the_lock_screen_hears_what_rings() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new("ringing");
    let places = folder.places();
    let told = || fs::read_to_string(&places.ringing).unwrap();
    places.show_ringing(false, "07:30").unwrap();
    assert_eq!(told(), "{\"kind\":\"alarm\",\"time\":\"07:30\"}\n");
    let mode = fs::metadata(&places.ringing).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    places.show_ringing(true, "00:00").unwrap();
    assert_eq!(told(), "{\"kind\":\"timer\",\"time\":\"00:00\"}\n");
    // Twice does no harm.
    places.hide_ringing();
    places.hide_ringing();
    assert!(!places.ringing.exists());
}

#[test]
fn a_book_that_cannot_be_written_leaves_the_old_one() {
    let folder = Folder::new("full");
    let places = folder.places();
    let mut book = Book::default();
    book.add_alarm(420, "Old").unwrap();
    places.keep(&book).unwrap();
    let new = places.book.with_extension("new");
    // A disk that is full, and one that cannot promise to have written.
    for device in ["/dev/full", "/dev/null"] {
        std::os::unix::fs::symlink(device, &new).unwrap();
        assert!(places.keep(&Book::default()).is_err(), "{device}");
        fs::remove_file(&new).unwrap();
        assert_eq!(places.book().unwrap(), book);
    }
    fs::create_dir(&new).unwrap();
    assert!(places.keep(&Book::default()).is_err());
    assert_eq!(places.book().unwrap(), book);
}

#[test]
fn a_change_wakes_whoever_listens() {
    let folder = Folder::new("tell");
    let places = folder.places();
    places.keep(&Book::default()).unwrap(); // nobody listens yet
    let listener = Listener::new(&places).unwrap();
    // One that was stopped has left its socket behind.
    let gone = places.listeners.join("1");
    drop(UnixDatagram::bind(&gone).unwrap());
    // Something else that lies there is not ours to remove.
    let other = places.listeners.join("notes");
    fs::write(&other, "").unwrap();
    let start = std::time::Instant::now();
    for _ in 0..3 {
        places.keep(&Book::default()).unwrap();
    }
    listener.wait(Duration::from_secs(60));
    assert!(start.elapsed() < Duration::from_secs(30));
    assert!(!gone.exists() && other.exists());
    // The three changes were one, so now it waits.
    let start = std::time::Instant::now();
    listener.wait(Duration::from_millis(50));
    assert!(start.elapsed() >= Duration::from_millis(45));
    listener.wait(Duration::ZERO);
    let place = listener.place.clone();
    drop(listener);
    assert!(!place.exists());
    // The name of a socket has room for about a hundred letters.
    let deep = Places {
        listeners: folder.0.join("x".repeat(120)),
        ..places.clone()
    };
    assert!(Listener::new(&deep).is_err());
    let blocked = Places {
        listeners: places.book.clone(),
        ..places
    };
    assert!(Listener::new(&blocked).is_err());
}

#[test]
fn it_is_later_than_the_day_this_was_written() {
    assert!(now() > 1_798_000_000_000);
}

#[test]
fn the_city_of_this_computer_is_known_by_its_zone() {
    let folder = Folder::new("home");
    let mut places = folder.places();
    assert_eq!(places.home_city().unwrap().zone, "Europe/London");
    // As /etc/localtime: a link into the folder of the zones.
    let link = folder.0.join("localtime");
    std::os::unix::fs::symlink("/usr/share/zoneinfo/Asia/Tokyo", &link).unwrap();
    places.home = link;
    assert_eq!(places.home_city().unwrap().country, "JP");
    // Universal time has no city, a copy says no name, and a file may be missing.
    for home in ["/usr/share/zoneinfo/Etc/UTC", "/etc/hostname", "/nowhere"] {
        places.home = home.into();
        assert_eq!(places.home_city(), None, "{home}");
    }
    places.zones = "/nowhere".into();
    assert_eq!(places.home_city(), None);
}

#[test]
fn a_file_that_is_too_large_is_not_cut() {
    let folder = Folder::new("large");
    let places = folder.places();
    fs::create_dir_all(places.book.parent().unwrap()).unwrap();
    for (size, is_read) in [(1 << 20, true), ((1 << 20) + 1, false)] {
        fs::write(&places.book, vec![b'a'; size]).unwrap();
        assert_eq!(places.book().is_ok(), is_read, "{size}");
    }
}
