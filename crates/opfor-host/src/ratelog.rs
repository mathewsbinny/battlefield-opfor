//! Log every distinct line; fold runs of the same line.
//!
//! Menus poll some commands every frame (`isInParty`, `canSave` ...). Each new line is logged at
//! once; a line equal to the previous one is counted instead, and the count is logged when a
//! different line comes, or every [`REPEAT_FLUSH_SECS`] while the run goes on.

use std::time::{Duration, Instant};

/// How often a running repeat is summarised.
pub const REPEAT_FLUSH_SECS: u64 = 10;

/// The folding state of one log stream.
#[derive(Debug, Default)]
pub struct Folder {
    last: Option<String>,
    repeats: u64,
    since: Option<Instant>,
}

impl Folder {
    /// The lines to write for `line` arriving at `now`.
    pub fn note(&mut self, line: &str, now: Instant) -> Vec<String> {
        let mut out = Vec::new();
        if self.last.as_deref() == Some(line) {
            self.repeats += 1;
            let flush = self
                .since
                .is_none_or(|t| now.duration_since(t) >= Duration::from_secs(REPEAT_FLUSH_SECS));
            if flush {
                out.push(format!("{line}  (repeated {} more times)", self.repeats));
                self.repeats = 0;
                self.since = Some(now);
            }
            return out;
        }
        if self.repeats > 0
            && let Some(prev) = &self.last
        {
            out.push(format!("{prev}  (repeated {} more times)", self.repeats));
        }
        out.push(line.to_string());
        self.last = Some(line.to_string());
        self.repeats = 0;
        self.since = Some(now);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinct_lines_pass_and_repeats_fold() {
        let mut f = Folder::default();
        let t0 = Instant::now();
        assert_eq!(f.note("a", t0), vec!["a"]);
        assert!(f.note("a", t0 + Duration::from_millis(16)).is_empty());
        assert!(f.note("a", t0 + Duration::from_millis(32)).is_empty());
        assert_eq!(
            f.note("b", t0 + Duration::from_millis(48)),
            vec!["a  (repeated 2 more times)", "b"]
        );
        assert_eq!(f.note("c", t0 + Duration::from_millis(64)), vec!["c"]);
    }

    #[test]
    fn a_long_run_is_summarised_periodically() {
        let mut f = Folder::default();
        let t0 = Instant::now();
        let _ = f.note("poll", t0);
        let mut emitted = 0;
        for k in 1..=60 * 30 {
            // 30 s at 60 frames per second
            emitted += f
                .note("poll", t0 + Duration::from_millis(k * 1000 / 60))
                .len();
        }
        assert_eq!(emitted, 3, "one summary per 10 s");
    }
}
