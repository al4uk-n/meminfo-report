use meminfo_core::pressure_status;

#[test]
fn warning_threshold_is_inclusive() {
    assert_eq!(pressure_status(90.0, 90.0, 95.0), 1);
}

#[test]
fn critical_threshold_wins() {
    assert_eq!(pressure_status(95.0, 90.0, 95.0), 2);
}
