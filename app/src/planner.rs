// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Asks systemd on a thread of its own, so that the window never waits.

use std::rc::Rc;
use std::sync::mpsc::{channel, Sender};
use std::thread::JoinHandle;

enum Word {
    Plan,
    End,
}

/// The thread that plans the next ring.
#[derive(Debug)]
pub struct Planner {
    ask: Sender<Word>,
    thread: JoinHandle<()>,
}

impl Planner {
    /// `plan` asks systemd. Many changes at once need only one plan.
    pub fn new(mut plan: impl FnMut() + Send + 'static) -> Self {
        let (ask, asked) = channel();
        let thread = std::thread::spawn(move || {
            while let Ok(Word::Plan) = asked.recv() {
                let is_last = asked.try_iter().any(|word| matches!(word, Word::End));
                plan();
                if is_last {
                    break;
                }
            }
        });
        Self { ask, thread }
    }

    /// What the window calls after each change. It may be kept for longer than the planner.
    #[must_use]
    pub fn asker(&self) -> Rc<dyn Fn()> {
        let ask = self.ask.clone();
        Rc::new(move || ask.send(Word::Plan).unwrap_or_default())
    }

    /// Wait until the last change is planned, and end. The widgets of a closed window may still
    /// hold an asker, so the end is a word of its own and not the end of the askers.
    pub fn finish(self) {
        self.ask.send(Word::End).unwrap_or_default();
        drop(self.thread.join());
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::sync::Arc;

    use super::*;

    /// A planner that counts its plans. Each one lasts until a word comes or nobody can send one.
    fn counting() -> (Planner, Arc<AtomicUsize>, Sender<()>) {
        let (go, wait) = channel();
        let plans = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&plans);
        let planner = Planner::new(move || {
            count.fetch_add(1, SeqCst);
            wait.recv().unwrap_or_default();
        });
        (planner, plans, go)
    }

    #[test]
    fn a_planner_ends_although_the_window_still_holds_an_asker() {
        let (planner, plans, _go) = counting();
        let ask = planner.asker();
        planner.finish();
        ask();
        assert_eq!(plans.load(SeqCst), 0);
    }

    #[test]
    fn the_last_change_is_planned_before_the_end() {
        let (planner, plans, go) = counting();
        let ask = planner.asker();
        ask();
        ask();
        ask();
        drop(go);
        planner.finish();
        // One for the first change at least, and never more than there were changes.
        assert!((1..=3).contains(&plans.load(SeqCst)));
    }

    #[test]
    fn a_change_together_with_the_end_is_planned_once() {
        let (planner, plans, go) = counting();
        let ask = planner.asker();
        ask();
        while plans.load(SeqCst) == 0 {
            std::thread::yield_now();
        }
        // The first plan lasts, so these two wait together.
        ask();
        planner.ask.send(Word::End).unwrap();
        drop(go);
        planner.finish();
        assert_eq!(plans.load(SeqCst), 2);
    }
}
