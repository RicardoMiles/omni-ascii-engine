//! Timing samples and their summary (median / p95 / max, nearest rank).
//!
//! Kept in step with `omni-cli/src/stats.rs`; the two binaries share no
//! library crate.

/// Summary of one timing series, milliseconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    /// Sample count.
    pub n: usize,
    /// Median (nearest rank).
    pub median_ms: f64,
    /// 95th percentile (nearest rank).
    pub p95_ms: f64,
    /// Largest sample.
    pub max_ms: f64,
}

/// Nearest-rank percentile `q` in (0, 1] of sorted samples.
fn rank(sorted: &[u64], q: f64) -> u64 {
    let r = (q * sorted.len() as f64).ceil() as usize;
    sorted[r.clamp(1, sorted.len()) - 1]
}

/// Summarises nanosecond samples; `None` when empty.
pub fn summarize(samples_ns: &[u64]) -> Option<Summary> {
    if samples_ns.is_empty() {
        return None;
    }
    let mut s = samples_ns.to_vec();
    s.sort_unstable();
    let ms = |ns: u64| ns as f64 / 1e6;
    Some(Summary {
        n: s.len(),
        median_ms: ms(rank(&s, 0.5)),
        p95_ms: ms(rank(&s, 0.95)),
        max_ms: ms(s[s.len() - 1]),
    })
}

impl Summary {
    /// `{"n":..,"median_ms":..,"p95_ms":..,"max_ms":..}`.
    pub fn to_json(self) -> String {
        format!(
            "{{\"n\":{},\"median_ms\":{:.4},\"p95_ms\":{:.4},\"max_ms\":{:.4}}}",
            self.n, self.median_ms, self.p95_ms, self.max_ms
        )
    }
}

/// Peak resident set size of this process in KiB and how it was read.
///
/// Unix: `getrusage(RUSAGE_SELF).ru_maxrss`, which macOS reports in bytes and
/// Linux in KiB; both are converted to KiB. Other platforms: `None`.
pub fn rss_kib() -> Option<(u64, &'static str)> {
    peak_rss_kib().map(|k| (k, "peak ru_maxrss, getrusage(RUSAGE_SELF), KiB"))
}

#[cfg(unix)]
#[allow(unsafe_code)]
fn peak_rss_kib() -> Option<u64> {
    // SAFETY: `rusage` is a plain C struct for which all-zero bytes are a
    // valid value, and `getrusage` only writes into the struct we own.
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: valid `who` constant and a valid, exclusive pointer.
    if unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) } != 0 {
        return None;
    }
    let max = u64::try_from(usage.ru_maxrss).ok()?;
    Some(if cfg!(target_os = "macos") {
        max / 1024
    } else {
        max
    })
}

#[cfg(not(unix))]
fn peak_rss_kib() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_rank() {
        let v: Vec<u64> = (1..=100).rev().map(|i| i * 1_000_000).collect();
        let s = summarize(&v).unwrap();
        assert_eq!(
            (s.n, s.median_ms, s.p95_ms, s.max_ms),
            (100, 50.0, 95.0, 100.0)
        );
        let one = summarize(&[2_500_000]).unwrap();
        assert_eq!((one.median_ms, one.p95_ms, one.max_ms), (2.5, 2.5, 2.5));
        assert!(summarize(&[]).is_none());
        let (kib, _) = rss_kib().expect("getrusage works on this platform");
        assert!(kib > 100 && kib < 4 * 1024 * 1024, "{kib} KiB");
        assert_eq!(
            one.to_json(),
            "{\"n\":1,\"median_ms\":2.5000,\"p95_ms\":2.5000,\"max_ms\":2.5000}"
        );
    }
}
