//! Behaviour of `ResourceMonitor`: counters, limit checks, utilisation, snapshots, reset.

use std::time::Duration;
use wasm_sandbox::ResourceMonitor;
use wasm_sandbox::error::ResourceKind;

fn monitor() -> ResourceMonitor {
    ResourceMonitor::new(None)
}

#[test]
fn a_new_monitor_reports_zeros() {
    let u = monitor().get_current_usage();
    assert_eq!(u.memory.current_bytes, 0);
    assert_eq!(u.memory.peak_bytes, 0);
    assert_eq!(u.cpu.function_calls, 0);
    assert_eq!(u.io.network_requests, 0);
    assert!(u.timeline.is_empty());
}

#[test]
fn counters_add_up() {
    let mut m = monitor();
    m.record_allocation(10);
    m.record_allocation(10);
    m.record_deallocation(10);
    m.record_function_call();
    m.record_function_call();
    m.record_function_call();
    m.record_instructions(5);
    m.record_instructions(7);
    m.record_file_open();
    m.record_file_open();
    m.record_file_read(100);
    m.record_file_read(23);
    m.record_file_write(4);
    m.record_file_write(5);
    m.record_network_request();
    m.update_cpu_time(Duration::from_millis(9));
    let u = m.get_detailed_usage();
    assert_eq!(u.memory.allocations, 2);
    assert_eq!(u.memory.deallocations, 1);
    assert_eq!(u.cpu.function_calls, 3);
    assert_eq!(u.cpu.instructions_executed, 12);
    assert_eq!(u.io.files_opened, 2);
    assert_eq!(u.io.bytes_read, 123);
    assert_eq!(u.io.bytes_written, 9);
    assert_eq!(u.io.network_requests, 1);
    assert_eq!(u.cpu.time_spent, Duration::from_millis(9));
}

#[test]
fn peak_memory_never_goes_down() {
    let mut m = monitor();
    m.update_memory(100);
    m.update_memory(300);
    m.update_memory(200);
    let u = m.get_current_usage();
    assert_eq!(u.memory.current_bytes, 200);
    assert_eq!(u.memory.peak_bytes, 300);
    m.update_memory(300);
    assert_eq!(m.get_current_usage().memory.peak_bytes, 300);
}

#[test]
fn detailed_and_current_usage_agree() {
    let mut m = monitor();
    m.update_memory(42);
    m.record_function_call();
    let (a, b) = (m.get_detailed_usage(), m.get_current_usage());
    assert_eq!(a.memory.current_bytes, b.memory.current_bytes);
    assert_eq!(a.cpu.function_calls, b.cpu.function_calls);
    assert_eq!(a.memory.current_bytes, 42);
}

#[test]
fn limit_check_fires_only_above_the_limit() {
    let mut m = monitor();
    m.update_memory(100);
    assert!(m.check_resource_limit(&ResourceKind::Memory, 100).is_none());
    assert!(m.check_resource_limit(&ResourceKind::Memory, 101).is_none());
    let (used, msg) = m.check_resource_limit(&ResourceKind::Memory, 99).unwrap();
    assert_eq!(used, 100);
    assert!(msg.contains("100") && msg.contains("99"), "{msg}");

    m.update_cpu_time(Duration::from_millis(50));
    assert!(m.check_resource_limit(&ResourceKind::CpuTime, 50).is_none());
    let (used, msg) = m.check_resource_limit(&ResourceKind::CpuTime, 49).unwrap();
    assert_eq!(used, 50);
    assert!(msg.starts_with("CPU time"), "{msg}");

    m.record_file_open();
    m.record_file_open();
    assert!(
        m.check_resource_limit(&ResourceKind::FileHandles, 2)
            .is_none()
    );
    let (used, msg) = m
        .check_resource_limit(&ResourceKind::FileHandles, 1)
        .unwrap();
    assert_eq!(used, 2);
    assert!(msg.starts_with("File handles"), "{msg}");

    m.record_network_request();
    assert!(
        m.check_resource_limit(&ResourceKind::NetworkConnections, 1)
            .is_none()
    );
    let (used, msg) = m
        .check_resource_limit(&ResourceKind::NetworkConnections, 0)
        .unwrap();
    assert_eq!(used, 1);
    assert!(msg.starts_with("Network requests"), "{msg}");
}

#[test]
fn execution_time_limit_uses_wall_clock() {
    let m = monitor();
    assert!(
        m.check_resource_limit(&ResourceKind::ExecutionTime, 60_000)
            .is_none()
    );
    std::thread::sleep(Duration::from_millis(30));
    let (used, msg) = m
        .check_resource_limit(&ResourceKind::ExecutionTime, 5)
        .unwrap();
    assert!(used >= 30, "{used}");
    assert!(msg.starts_with("Execution time"), "{msg}");
}

#[test]
fn fuel_is_not_tracked() {
    let m = monitor();
    assert!(m.check_resource_limit(&ResourceKind::Fuel, 0).is_none());
    assert_eq!(m.get_utilization(&ResourceKind::Fuel, 10), 0.0);
}

#[test]
fn utilization_is_a_capped_percentage() {
    let mut m = monitor();
    m.update_memory(50);
    assert_eq!(m.get_utilization(&ResourceKind::Memory, 100), 50.0);
    assert_eq!(m.get_utilization(&ResourceKind::Memory, 200), 25.0);
    assert_eq!(m.get_utilization(&ResourceKind::Memory, 10), 100.0);
    assert_eq!(m.get_utilization(&ResourceKind::Memory, 0), 0.0);

    m.update_cpu_time(Duration::from_millis(30));
    assert_eq!(m.get_utilization(&ResourceKind::CpuTime, 120), 25.0);
    m.record_file_open();
    assert_eq!(m.get_utilization(&ResourceKind::FileHandles, 4), 25.0);
    m.record_network_request();
    m.record_network_request();
    assert_eq!(
        m.get_utilization(&ResourceKind::NetworkConnections, 8),
        25.0
    );
    let t = m.get_utilization(&ResourceKind::ExecutionTime, 3_600_000);
    assert!((0.0..1.0).contains(&t), "{t}");
}

#[test]
fn snapshots_record_state_and_are_capped_at_100() {
    let mut m = monitor();
    m.update_memory(777);
    m.update_cpu_time(Duration::from_millis(12));
    m.record_file_open();
    m.record_file_open();
    m.record_file_open();
    m.record_file_write(1);
    m.take_snapshot();
    let snap = m.get_current_usage().timeline.pop().unwrap();
    assert_eq!(snap.memory_bytes, 777);
    assert_eq!(snap.cpu_time_ms, 12);
    assert_eq!(snap.active_handles, 2);
    assert!(snap.timestamp > 1_600_000_000_000);

    for _ in 0..150 {
        m.take_snapshot();
    }
    assert_eq!(m.get_current_usage().timeline.len(), 100);
}

#[test]
fn reset_clears_everything() {
    let mut m = monitor();
    m.update_memory(10);
    m.record_function_call();
    m.record_file_open();
    m.record_network_request();
    m.update_cpu_time(Duration::from_millis(3));
    m.record_instructions(9);
    m.record_allocation(1);
    m.record_file_read(2);
    m.take_snapshot();
    m.reset();
    let u = m.get_current_usage();
    assert_eq!(u.memory.current_bytes, 0);
    assert_eq!(u.memory.peak_bytes, 0);
    assert_eq!(u.memory.allocations, 0);
    assert_eq!(u.cpu.function_calls, 0);
    assert_eq!(u.cpu.instructions_executed, 0);
    assert_eq!(u.cpu.time_spent, Duration::ZERO);
    assert_eq!(u.io.files_opened, 0);
    assert_eq!(u.io.bytes_read, 0);
    assert_eq!(u.io.network_requests, 0);
    assert!(u.timeline.is_empty());
}

#[test]
fn snapshots_are_taken_at_most_once_a_second() {
    let mut m = monitor();
    m.update_memory(1);
    m.update_memory(2);
    assert!(
        m.get_current_usage().timeline.is_empty(),
        "no snapshot inside the first second"
    );
    std::thread::sleep(Duration::from_millis(1100));
    m.update_memory(3);
    assert_eq!(m.get_current_usage().timeline.len(), 1);
    m.update_cpu_time(Duration::from_millis(1));
    assert_eq!(
        m.get_current_usage().timeline.len(),
        1,
        "a second update right after does not snapshot again"
    );
}

#[test]
fn execution_time_utilization_grows_with_the_wall_clock() {
    let m = monitor();
    std::thread::sleep(Duration::from_millis(30));
    let u = m.get_utilization(&ResourceKind::ExecutionTime, 60_000);
    assert!(u > 0.0, "{u}");
}
