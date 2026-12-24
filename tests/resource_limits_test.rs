//! Tests for the resource trackers in `security::resource_limits`.
//!
//! One group per public item. Time-based tests use margins of 50 ms or more so a loaded machine
//! does not flip them; every limit has a test on each side of its boundary.

use std::thread::sleep;
use std::time::{Duration, Instant};

use wasm_sandbox::Error;
use wasm_sandbox::security::resource_limits::{
    CpuResourceTracker, IoResourceTracker, MemoryResourceTracker, ResourceLimitManager,
    TimeResourceTracker,
};
use wasm_sandbox::security::{CpuLimits, IoLimits, MemoryLimits, ResourceLimits, TimeLimits};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn is_limit<T: std::fmt::Debug>(r: wasm_sandbox::Result<T>, needle: &str) -> bool {
    matches!(r, Err(Error::ResourceLimit { ref message }) if message.contains(needle))
}

fn is_timeout<T: std::fmt::Debug>(r: wasm_sandbox::Result<T>, op: &str) -> bool {
    matches!(r, Err(Error::Timeout { ref operation, .. }) if operation == op)
}

// ------------------------------------------------------------ MemoryResourceTracker

fn mem(max: u32, reserved: u32, rate: Option<u32>) -> MemoryResourceTracker {
    MemoryResourceTracker::new(&MemoryLimits {
        max_memory_pages: max,
        reserved_memory_pages: reserved,
        max_growth_rate: rate,
        max_tables: 1,
    })
}

#[test]
fn memory_new_copies_the_page_limit_and_starts_at_the_reserved_pages() {
    let t = mem(100, 10, None);
    assert_eq!(t.max_memory_pages, 100);
    assert_eq!(t.current_pages(), 10);
    assert_eq!(t.peak_pages(), 10);
}

#[test]
fn memory_allocation_up_to_the_limit_is_allowed_and_one_page_more_is_not() {
    let t = mem(100, 10, None);
    assert!(t.check_allocation(90).is_ok());
    assert!(is_limit(
        t.check_allocation(91),
        "Memory allocation of 91 pages would exceed limit of 100 pages"
    ));
}

#[test]
fn memory_check_allocation_does_not_change_usage() {
    let t = mem(100, 0, None);
    t.check_allocation(50).unwrap();
    assert_eq!(t.current_pages(), 0);
    assert!(t.check_allocation(100).is_ok());
}

#[test]
fn memory_update_adds_to_current_and_tightens_the_next_check() {
    let t = mem(100, 0, None);
    t.update(60);
    assert_eq!(t.current_pages(), 60);
    assert!(t.check_allocation(40).is_ok());
    assert!(t.check_allocation(41).is_err());
    t.update(5);
    assert_eq!(t.current_pages(), 65);
}

#[test]
fn memory_peak_follows_update_and_reset_peak_drops_it_to_current() {
    let t = mem(1000, 5, None);
    t.update(10);
    assert_eq!(t.peak_pages(), 15);
    t.reset_peak();
    assert_eq!(t.peak_pages(), t.current_pages());
    t.update(1);
    assert_eq!(t.peak_pages(), 16);
}

#[test]
fn memory_growth_rate_allows_the_limit_and_rejects_the_excess_in_one_window() {
    let t = mem(1000, 0, Some(10));
    assert!(t.check_allocation(10).is_ok());
    assert!(is_limit(
        t.check_allocation(1),
        "Memory growth rate of 11 pages/s exceeds limit of 10 pages/s"
    ));
}

#[test]
fn memory_growth_rate_window_expires_after_a_second() {
    let t = mem(1000, 0, Some(10));
    assert!(t.check_allocation(10).is_ok());
    sleep(ms(1100));
    assert!(t.check_allocation(10).is_ok());
}

#[test]
fn memory_page_limit_is_checked_before_the_growth_rate() {
    let t = mem(5, 0, Some(1000));
    assert!(is_limit(
        t.check_allocation(6),
        "would exceed limit of 5 pages"
    ));
}

#[test]
fn memory_clones_share_counters() {
    let t = mem(100, 0, None);
    let c = t.clone();
    c.update(7);
    assert_eq!(t.current_pages(), 7);
}

// ---------------------------------------------------------------- CpuResourceTracker

fn cpu(max_ms: u64, pct: Option<u8>, threads: Option<u32>) -> CpuResourceTracker {
    CpuResourceTracker::new(&CpuLimits {
        max_execution_time_ms: max_ms,
        cpu_usage_percentage: pct,
        max_threads: threads,
    })
}

#[test]
fn cpu_new_copies_the_limits_and_starts_idle() {
    let t = cpu(1500, Some(40), Some(3));
    assert_eq!(t.max_execution_time, ms(1500));
    assert_eq!(t.cpu_usage_percentage, Some(40));
    assert_eq!(t.max_threads, Some(3));
    assert_eq!(t.total_time_ms(), 0);
    assert_eq!(t.active_threads(), 0);
    assert!(t.check_time_limit().is_ok());
}

#[test]
fn cpu_running_time_counts_toward_total_and_the_limit() {
    let t = cpu(20, None, None);
    t.start_execution();
    sleep(ms(80));
    assert!(t.total_time_ms() >= 70);
    assert!(is_timeout(t.check_time_limit(), "execution"));
}

#[test]
fn cpu_under_the_limit_is_ok_while_running() {
    let t = cpu(60_000, None, None);
    t.start_execution();
    sleep(ms(30));
    assert!(t.check_time_limit().is_ok());
}

#[test]
fn cpu_stop_execution_banks_the_time_and_stops_the_clock() {
    let t = cpu(60_000, None, None);
    t.start_execution();
    sleep(ms(60));
    t.stop_execution();
    let banked = t.total_time_ms();
    assert!(banked >= 50);
    sleep(ms(60));
    assert_eq!(t.total_time_ms(), banked);
}

#[test]
fn cpu_stop_without_start_is_a_no_op() {
    let t = cpu(60_000, None, None);
    t.stop_execution();
    assert_eq!(t.total_time_ms(), 0);
}

#[test]
fn cpu_second_start_does_not_restart_the_clock() {
    let t = cpu(60_000, None, None);
    t.start_execution();
    sleep(ms(60));
    t.start_execution();
    assert!(t.total_time_ms() >= 50);
}

#[test]
fn cpu_banked_time_accumulates_across_runs_and_counts_against_the_limit() {
    let t = cpu(80, None, None);
    for _ in 0..2 {
        t.start_execution();
        sleep(ms(60));
        t.stop_execution();
    }
    assert!(t.total_time_ms() >= 110);
    assert!(is_timeout(t.check_time_limit(), "execution"));
}

#[test]
fn cpu_thread_limit_rejects_the_extra_thread_and_rolls_back_the_count() {
    let t = cpu(1000, None, Some(2));
    t.register_thread().unwrap();
    t.register_thread().unwrap();
    assert!(is_limit(t.register_thread(), "Thread limit of 2 exceeded"));
    assert_eq!(t.active_threads(), 2);
    t.unregister_thread();
    assert_eq!(t.active_threads(), 1);
    assert!(t.register_thread().is_ok());
}

#[test]
fn cpu_without_a_thread_limit_counts_every_thread() {
    let t = cpu(1000, None, None);
    for _ in 0..50 {
        t.register_thread().unwrap();
    }
    assert_eq!(t.active_threads(), 50);
}

#[test]
fn cpu_throttling_sleeps_in_proportion_to_the_idle_share() {
    // 10% target usage sleeps (100 - 10) * 10 us = 900 us.
    let t = cpu(1000, Some(10), None);
    let start = Instant::now();
    t.apply_throttling();
    assert!(start.elapsed() >= Duration::from_micros(900));
}

#[test]
fn cpu_throttling_with_a_lower_target_sleeps_longer() {
    let low = cpu(1000, Some(1), None);
    let start = Instant::now();
    for _ in 0..20 {
        low.apply_throttling();
    }
    // 20 sleeps of at least 990 us each.
    assert!(start.elapsed() >= Duration::from_micros(19_800));
}

#[test]
fn cpu_throttling_is_skipped_at_full_usage_and_when_unset() {
    let full = cpu(1000, Some(100), None);
    let none = cpu(1000, None, None);
    let over = cpu(1000, Some(200), None);
    let start = Instant::now();
    for _ in 0..200 {
        full.apply_throttling();
        none.apply_throttling();
        over.apply_throttling();
    }
    // 600 calls; if any slept even 100 us the total would pass 60 ms.
    assert!(start.elapsed() < ms(60));
}

#[test]
fn cpu_zero_limit_is_not_exceeded_until_time_has_actually_been_spent() {
    // total 0 ms against a 0 ms limit is not "over" the limit (strictly greater is required).
    let t = cpu(0, None, None);
    assert!(t.check_time_limit().is_ok());
}

#[test]
fn cpu_throttling_at_zero_percent_does_not_sleep() {
    // 0% is the "unset" edge: the sleep formula only applies above 0. 50 calls that each slept
    // would take at least 50 ms; none sleeping takes microseconds.
    let t = cpu(1000, Some(0), None);
    let start = Instant::now();
    for _ in 0..50 {
        t.apply_throttling();
    }
    assert!(start.elapsed() < ms(40));
}

// ----------------------------------------------------------------- IoResourceTracker

#[allow(clippy::too_many_arguments)]
fn io(
    files: u32,
    rps: Option<u64>,
    wps: Option<u64>,
    tr: Option<u64>,
    tw: Option<u64>,
) -> IoResourceTracker {
    IoResourceTracker::new(&IoLimits {
        max_open_files: files,
        max_read_bytes_per_second: rps,
        max_write_bytes_per_second: wps,
        max_total_read_bytes: tr,
        max_total_write_bytes: tw,
    })
}

#[test]
fn io_new_copies_the_limits_and_starts_at_zero() {
    let t = io(7, Some(1), Some(2), Some(3), Some(4));
    assert_eq!(t.max_open_files, 7);
    assert_eq!(t.max_read_bytes_per_second, Some(1));
    assert_eq!(t.max_write_bytes_per_second, Some(2));
    assert_eq!(t.max_total_read_bytes, Some(3));
    assert_eq!(t.max_total_write_bytes, Some(4));
    assert_eq!((t.open_files(), t.total_read(), t.total_write()), (0, 0, 0));
    assert_eq!((t.read_rate(), t.write_rate()), (0, 0));
}

#[test]
fn io_open_limit_rejects_the_extra_file_and_rolls_back() {
    let t = io(2, None, None, None, None);
    t.register_open().unwrap();
    t.register_open().unwrap();
    assert!(is_limit(t.register_open(), "Open file limit of 2 exceeded"));
    assert_eq!(t.open_files(), 2);
    t.register_close();
    assert_eq!(t.open_files(), 1);
    assert!(t.register_open().is_ok());
}

#[test]
fn io_read_total_limit_is_inclusive() {
    let t = io(1, None, None, Some(100), None);
    t.register_read(60).unwrap();
    t.register_read(40).unwrap();
    assert_eq!(t.total_read(), 100);
    assert!(is_limit(
        t.register_read(1),
        "Total read limit of 100 bytes exceeded"
    ));
}

#[test]
fn io_write_total_limit_is_inclusive() {
    let t = io(1, None, None, None, Some(100));
    t.register_write(100).unwrap();
    assert_eq!(t.total_write(), 100);
    assert!(is_limit(
        t.register_write(1),
        "Total write limit of 100 bytes exceeded"
    ));
}

#[test]
fn io_read_and_write_totals_are_independent() {
    let t = io(1, None, None, Some(10), Some(10));
    t.register_read(10).unwrap();
    t.register_write(10).unwrap();
    assert_eq!((t.total_read(), t.total_write()), (10, 10));
}

#[test]
fn io_without_total_limits_accepts_any_volume() {
    let t = io(1, None, None, None, None);
    t.register_read(u64::MAX / 4).unwrap();
    t.register_write(u64::MAX / 4).unwrap();
}

#[test]
fn io_read_rate_limit_rejects_the_excess_within_a_window() {
    let t = io(1, Some(100), None, None, None);
    t.register_read(60).unwrap();
    assert_eq!(t.read_rate(), 60);
    assert!(is_limit(
        t.register_read(50),
        "Read rate limit of 100 bytes/s exceeded"
    ));
}

#[test]
fn io_write_rate_limit_rejects_the_excess_within_a_window() {
    let t = io(1, None, Some(100), None, None);
    t.register_write(100).unwrap();
    assert_eq!(t.write_rate(), 100);
    assert!(is_limit(
        t.register_write(1),
        "Write rate limit of 100 bytes/s exceeded"
    ));
}

#[test]
fn io_read_rate_is_separate_from_write_rate() {
    let t = io(1, Some(100), Some(100), None, None);
    t.register_read(100).unwrap();
    t.register_write(100).unwrap();
    assert_eq!((t.read_rate(), t.write_rate()), (100, 100));
}

#[test]
fn io_rate_window_expires_after_a_second() {
    let t = io(1, Some(100), Some(100), None, None);
    t.register_read(100).unwrap();
    t.register_write(100).unwrap();
    sleep(ms(1100));
    assert_eq!((t.read_rate(), t.write_rate()), (0, 0));
    assert!(t.register_read(100).is_ok());
    assert!(t.register_write(100).is_ok());
}

// --------------------------------------------------------------- TimeResourceTracker

fn time(total: u64, idle: Option<u64>) -> TimeResourceTracker {
    TimeResourceTracker::new(&TimeLimits {
        max_total_time_ms: total,
        max_idle_time_ms: idle,
    })
}

#[test]
fn time_new_copies_the_limits() {
    let t = time(1500, Some(250));
    assert_eq!(t.max_total_time, ms(1500));
    assert_eq!(t.max_idle_time, Some(ms(250)));
    assert_eq!(time(1, None).max_idle_time, None);
}

#[test]
fn time_within_limits_is_ok() {
    assert!(time(60_000, Some(60_000)).check_limits().is_ok());
}

#[test]
fn time_total_limit_reports_a_total_time_timeout() {
    let t = time(40, None);
    sleep(ms(100));
    assert!(is_timeout(t.check_limits(), "total time"));
}

#[test]
fn time_idle_limit_reports_a_resource_limit() {
    let t = time(60_000, Some(40));
    sleep(ms(100));
    assert!(is_limit(
        t.check_limits(),
        "Idle time limit of 40ms exceeded"
    ));
}

#[test]
fn time_no_idle_limit_means_idleness_is_fine() {
    let t = time(60_000, None);
    sleep(ms(100));
    assert!(t.check_limits().is_ok());
}

#[test]
fn time_total_limit_wins_when_both_are_exceeded() {
    let t = time(40, Some(40));
    sleep(ms(100));
    assert!(is_timeout(t.check_limits(), "total time"));
}

#[test]
fn time_register_activity_resets_the_idle_clock_only() {
    let t = time(60_000, Some(150));
    sleep(ms(100));
    t.register_activity();
    sleep(ms(100));
    // 200 ms since creation but only ~100 ms idle: under the 150 ms idle limit.
    assert!(t.check_limits().is_ok());
    assert!(t.elapsed_ms() >= 190);
}

#[test]
fn time_elapsed_and_idle_ms_measure_from_creation_and_last_activity() {
    let t = time(60_000, None);
    sleep(ms(80));
    assert!(t.elapsed_ms() >= 70);
    assert!(t.idle_ms() >= 70);
    t.register_activity();
    assert!(t.idle_ms() < 50);
    assert!(t.elapsed_ms() >= 70);
}

// ------------------------------------------------------------ ResourceLimitManager

fn limits(total_ms: u64, exec_ms: u64, fuel: Option<u64>) -> ResourceLimits {
    ResourceLimits {
        memory: MemoryLimits {
            max_memory_pages: 321,
            reserved_memory_pages: 0,
            max_growth_rate: None,
            max_tables: 1,
        },
        cpu: CpuLimits {
            max_execution_time_ms: exec_ms,
            cpu_usage_percentage: None,
            max_threads: Some(9),
        },
        io: IoLimits {
            max_open_files: 11,
            max_read_bytes_per_second: None,
            max_write_bytes_per_second: None,
            max_total_read_bytes: None,
            max_total_write_bytes: None,
        },
        time: TimeLimits {
            max_total_time_ms: total_ms,
            max_idle_time_ms: None,
        },
        fuel,
    }
}

#[test]
fn manager_new_wires_every_tracker_from_its_own_limits() {
    let m = ResourceLimitManager::new(&limits(4000, 2000, Some(50)));
    assert_eq!(m.memory.max_memory_pages, 321);
    assert_eq!(m.cpu.max_execution_time, ms(2000));
    assert_eq!(m.cpu.max_threads, Some(9));
    assert_eq!(m.io.max_open_files, 11);
    assert_eq!(m.time.max_total_time, ms(4000));
    assert_eq!(m.get_remaining_fuel(), Some(50));
}

#[test]
fn manager_check_all_limits_passes_when_nothing_is_exceeded() {
    let m = ResourceLimitManager::new(&limits(60_000, 60_000, Some(1)));
    assert!(m.check_all_limits().is_ok());
    let no_fuel = ResourceLimitManager::new(&limits(60_000, 60_000, None));
    assert!(no_fuel.check_all_limits().is_ok());
}

#[test]
fn manager_check_all_limits_reports_the_total_time_limit() {
    let m = ResourceLimitManager::new(&limits(30, 60_000, None));
    sleep(ms(80));
    assert!(is_timeout(m.check_all_limits(), "total time"));
}

#[test]
fn manager_check_all_limits_reports_the_cpu_limit() {
    let m = ResourceLimitManager::new(&limits(60_000, 20, None));
    m.cpu.start_execution();
    sleep(ms(80));
    assert!(is_timeout(m.check_all_limits(), "execution"));
}

#[test]
fn manager_check_all_limits_reports_exhausted_fuel() {
    let m = ResourceLimitManager::new(&limits(60_000, 60_000, Some(3)));
    m.consume_fuel(3).unwrap();
    assert!(is_limit(m.check_all_limits(), "Fuel limit exceeded"));
}

#[test]
fn manager_consume_fuel_deducts_and_allows_exactly_the_remainder() {
    let m = ResourceLimitManager::new(&limits(60_000, 60_000, Some(10)));
    m.consume_fuel(4).unwrap();
    assert_eq!(m.get_remaining_fuel(), Some(6));
    m.consume_fuel(6).unwrap();
    assert_eq!(m.get_remaining_fuel(), Some(0));
}

#[test]
fn manager_consume_fuel_over_the_remainder_fails_and_changes_nothing() {
    let m = ResourceLimitManager::new(&limits(60_000, 60_000, Some(6)));
    assert!(is_limit(
        m.consume_fuel(7),
        "Not enough fuel: requested 7, available 6"
    ));
    assert_eq!(m.get_remaining_fuel(), Some(6));
}

#[test]
fn manager_without_fuel_metering_consume_is_a_no_op_and_remaining_is_none() {
    let m = ResourceLimitManager::new(&limits(60_000, 60_000, None));
    assert!(m.consume_fuel(1_000_000).is_ok());
    assert_eq!(m.get_remaining_fuel(), None);
}

#[test]
fn manager_add_and_reset_fuel_change_the_balance() {
    let m = ResourceLimitManager::new(&limits(60_000, 60_000, Some(10)));
    m.add_fuel(5).unwrap();
    assert_eq!(m.get_remaining_fuel(), Some(15));
    m.reset_fuel(3).unwrap();
    assert_eq!(m.get_remaining_fuel(), Some(3));
}

#[test]
fn manager_add_and_reset_fuel_without_metering_are_unsupported() {
    let m = ResourceLimitManager::new(&limits(60_000, 60_000, None));
    for r in [m.add_fuel(1), m.reset_fuel(1)] {
        assert!(matches!(
            r,
            Err(Error::UnsupportedOperation { ref message }) if message == "Fuel metering is not enabled"
        ));
    }
}

#[test]
fn manager_clones_share_the_fuel_balance() {
    let m = ResourceLimitManager::new(&limits(60_000, 60_000, Some(10)));
    let c = m.clone();
    c.consume_fuel(4).unwrap();
    assert_eq!(m.get_remaining_fuel(), Some(6));
}

#[test]
fn manager_monitor_thread_keeps_running_and_counts_as_activity() {
    let m = ResourceLimitManager::new(&limits(60_000, 60_000, None));
    let handle = m.start_monitor();
    sleep(ms(450));
    assert!(!handle.is_finished());
    // The monitor registers activity every ~100 ms, so the idle clock never reaches the elapsed
    // time. (The thread is detached on purpose: it loops until the process exits.)
    assert!(m.time.idle_ms() + 150 < m.time.elapsed_ms());
}
