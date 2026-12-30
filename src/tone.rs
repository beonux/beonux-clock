// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The sounds of the clock. They are calculated here, so no recording comes
//! with the program.

use std::f64::consts::TAU;

/// Samples in a second.
pub const RATE: u32 = 48_000;
/// How long one round of a sound is, in seconds.
pub const ROUND: u32 = 3;
/// The sounds, by the names that the book keeps.
pub const SOUNDS: [&str; 4] = ["bell", "chimes", "wood", "pulse"];

/// One stroke: when it begins in seconds, how high it is in hertz, and how loud.
type Stroke = (f64, f64, f64);

/// The strokes of a sound, its overtones with their strength, and how fast it fades.
fn score(name: &str) -> (&'static [Stroke], &'static [(f64, f64)], f64) {
    match name {
        "chimes" => (
            &[
                (0.0, 523.25, 0.8),
                (0.35, 659.26, 0.8),
                (0.7, 783.99, 0.9),
                (1.05, 1046.5, 1.0),
            ],
            &[(1.0, 1.0), (3.0, 0.2)],
            2.6,
        ),
        "wood" => (
            &[
                (0.0, 440.0, 1.0),
                (0.2, 554.37, 0.9),
                (0.4, 659.26, 1.0),
                (1.2, 440.0, 1.0),
                (1.4, 554.37, 0.9),
                (1.6, 659.26, 1.0),
            ],
            &[(1.0, 1.0), (4.0, 0.3)],
            11.0,
        ),
        "pulse" => (
            &[
                (0.0, 880.0, 1.0),
                (0.25, 880.0, 1.0),
                (0.5, 880.0, 1.0),
                (1.5, 880.0, 1.0),
                (1.75, 880.0, 1.0),
                (2.0, 880.0, 1.0),
            ],
            &[(1.0, 1.0), (2.0, 0.3), (3.0, 0.2)],
            14.0,
        ),
        _ => (
            &[(0.0, 587.33, 1.0), (1.0, 587.33, 0.8)],
            &[(1.0, 1.0), (2.0, 0.6), (2.4, 0.4), (3.0, 0.3), (5.4, 0.15)],
            3.0,
        ),
    }
}

/// One round of a sound, each sample between -1 and 1. It begins and ends with silence, so
/// rounds follow each other without a click. An unknown name rings the bell.
pub fn samples(name: &str) -> Vec<f64> {
    let (strokes, overtones, fade) = score(name);
    let all = f64::from(ROUND);
    let strength: f64 = overtones.iter().map(|tone| tone.1).sum();
    let sample = |at: u32| {
        let now = f64::from(at) / f64::from(RATE);
        let sum: f64 = strokes
            .iter()
            .filter(|stroke| now >= stroke.0)
            .map(|&(start, height, loud)| {
                let past = now - start;
                let wave: f64 = overtones
                    .iter()
                    .map(|&(times, part)| {
                        // Higher tones fade sooner, as they do on a real bell.
                        part * (TAU * height * times * past).sin()
                            * (-fade * times.sqrt() * past).exp()
                    })
                    .sum();
                // Five thousandths of a second to begin, so that nothing clicks.
                loud * wave / strength * (past / 0.005).min(1.0)
            })
            .sum();
        (sum * ((all - now) / 0.05).min(1.0) * 0.7).clamp(-1.0, 1.0)
    };
    (0..RATE * ROUND).map(sample).collect()
}

/// The same as a file with one channel of 16 bits, which every player reads.
pub fn wave(name: &str) -> Vec<u8> {
    let samples = samples(name);
    let size = RATE * ROUND * 2;
    let mut file = b"RIFF".to_vec();
    file.extend((36 + size).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16_u32.to_le_bytes());
    file.extend([1_u16, 1].map(u16::to_le_bytes).concat());
    file.extend([RATE, RATE * 2].map(u32::to_le_bytes).concat());
    file.extend([2_u16, 16].map(u16::to_le_bytes).concat());
    file.extend(b"data");
    file.extend(size.to_le_bytes());
    let whole = |sample: f64| (sample * f64::from(i16::MAX)).round() as i16;
    file.extend(
        samples
            .into_iter()
            .flat_map(|sample| whole(sample).to_le_bytes()),
    );
    file
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_begins_and_ends_with_silence() {
        for name in SOUNDS {
            let samples = samples(name);
            assert_eq!(samples.len(), 144_000);
            assert!(
                samples[0].abs() < 0.001 && samples[143_999].abs() < 0.001,
                "{name}"
            );
            let peak = samples
                .iter()
                .fold(0.0_f64, |most, sample| most.max(sample.abs()));
            assert!((0.2..=0.95).contains(&peak), "{name}: {peak}");
            let step = samples.windows(2).map(|two| (two[1] - two[0]).abs());
            assert!(step.fold(0.0, f64::max) < 0.35, "{name} does not click");
        }
    }

    #[test]
    fn no_two_sounds_are_the_same_and_an_unknown_one_is_the_bell() {
        let all = SOUNDS.map(samples);
        for (at, one) in all.iter().enumerate() {
            assert!(all[at + 1..].iter().all(|other| other != one));
        }
        assert_eq!(samples("trumpet"), all[0]);
    }

    #[test]
    fn the_file_says_how_it_is_to_be_played() {
        let file = wave("bell");
        assert_eq!(file.len(), 44 + 288_000);
        assert_eq!((&file[..4], &file[8..16]), (&b"RIFF"[..], &b"WAVEfmt "[..]));
        let number = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap());
        assert_eq!(
            [4, 24, 28, 40].map(number),
            [288_036, 48_000, 96_000, 288_000]
        );
        assert!(file[44..].iter().any(|&byte| byte != 0));
    }
}
