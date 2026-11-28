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

/// Resident set size in KiB and how it was read.
///
/// Linux: peak `VmHWM` from `/proc/self/status`. Elsewhere (macOS): the
/// current RSS from `ps -o rss=` (KiB), sampled when called. shortcut:
/// `getrusage` (ru_maxrss: bytes on macOS, KiB on Linux) needs libc and
/// `unsafe`, which this workspace denies; switch if a safe wrapper lands.
/// For peak RSS run the binary under `/usr/bin/time -l` (macOS prints
/// "maximum resident set size" in bytes).
pub fn rss_kib() -> Option<(u64, &'static str)> {
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        return parse_kib_field(&status, "VmHWM:")
            .map(|k| (k, "peak VmHWM, /proc/self/status, KiB"));
    }
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .ok()?;
    let kib = String::from_utf8_lossy(&out.stdout).trim().parse().ok()?;
    Some((kib, "current RSS at end of run, ps -o rss=, KiB"))
}

fn parse_kib_field(text: &str, field: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with(field))?;
    line[field.len()..].split_whitespace().next()?.parse().ok()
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
        assert_eq!(
            parse_kib_field("Name: x\nVmHWM:\t  1234 kB\n", "VmHWM:"),
            Some(1234)
        );
        assert_eq!(parse_kib_field("Name: x\n", "VmHWM:"), None);
        // `ps` may be refused inside a sandbox; then the reading is absent.
        if let Some((kib, _)) = rss_kib() {
            assert!(kib > 100 && kib < 4 * 1024 * 1024, "{kib} KiB");
        }
        assert_eq!(
            one.to_json(),
            "{\"n\":1,\"median_ms\":2.5000,\"p95_ms\":2.5000,\"max_ms\":2.5000}"
        );
    }
}
