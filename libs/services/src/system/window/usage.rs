use std::fs;
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProcessUsageInfo {
    pub cpu_percent: f64,
    pub ram_bytes: u64,
}

struct ProcSample {
    pid: u32,
    proc_jiffies: u64,
    total_jiffies: u64,
}

fn sample_state() -> &'static Mutex<Option<ProcSample>> {
    static STATE: OnceLock<Mutex<Option<ProcSample>>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(None))
}

pub fn process_usage(pid: u32) -> Option<ProcessUsageInfo> {
    let (proc_jiffies, ram_bytes) = read_proc_sample(pid)?;
    let total_jiffies = read_total_jiffies()?;

    let mut guard = sample_state().lock().unwrap_or_else(|err| err.into_inner());
    let cpu_percent = match &*guard {
        Some(previous) if previous.pid == pid && total_jiffies > previous.total_jiffies => {
            let proc_delta = proc_jiffies.saturating_sub(previous.proc_jiffies);
            let total_delta = total_jiffies - previous.total_jiffies;
            proc_delta as f64 / total_delta as f64 * 100.0
        }
        _ => 0.0,
    };
    *guard = Some(ProcSample {
        pid,
        proc_jiffies,
        total_jiffies,
    });
    Some(ProcessUsageInfo {
        cpu_percent,
        ram_bytes,
    })
}

fn read_proc_sample(pid: u32) -> Option<(u64, u64)> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let proc_jiffies = parse_proc_stat_jiffies(&stat)?;
    let status = fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let ram_bytes = parse_vm_rss_bytes(&status)?;
    Some((proc_jiffies, ram_bytes))
}

fn parse_proc_stat_jiffies(stat: &str) -> Option<u64> {
    let close = stat.rfind(')')?;
    let fields: Vec<&str> = stat[close + 1..].split_whitespace().collect();
    let utime: u64 = fields.get(11)?.parse().ok()?;
    let stime: u64 = fields.get(12)?.parse().ok()?;
    utime.checked_add(stime)
}

fn read_total_jiffies() -> Option<u64> {
    let stat = fs::read_to_string("/proc/stat").ok()?;
    let line = stat.lines().find(|line| line.starts_with("cpu "))?;
    line.split_whitespace()
        .skip(1)
        .map(|field| field.parse::<u64>().ok())
        .sum()
}

fn parse_vm_rss_bytes(status: &str) -> Option<u64> {
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kibibytes: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return kibibytes.checked_mul(1024);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proc_stat_jiffies_skip_a_comm_with_spaces_and_parens() {
        let line = "123 (Web Content) S 1 2 3 4 5 6 7 8 9 10 100 50 0 0 20 0 8 0 0 0 0 0";
        assert_eq!(parse_proc_stat_jiffies(line), Some(150));
        assert_eq!(parse_proc_stat_jiffies("garbage"), None);
    }

    #[test]
    fn vm_rss_bytes_come_from_status() {
        let status = "Name:\tfirefox\nVmRSS:\t   524288 kB\nVmSize:\t  999999 kB\n";
        assert_eq!(parse_vm_rss_bytes(status), Some(524_288 * 1024));
        assert_eq!(parse_vm_rss_bytes("Name:\tfirefox\n"), None);
    }

    #[test]
    fn usage_of_the_current_process_is_sampled() {
        let usage = process_usage(std::process::id()).expect("current process usage");
        assert!((0.0..=100.0).contains(&usage.cpu_percent));
        assert!(usage.ram_bytes > 0);
        assert_eq!(process_usage(u32::MAX), None);
    }
}
