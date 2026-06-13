use meminfo_core::meminfo::MemInfo;
use meminfo_core::pressure_status;

const SAMPLE: &str = r#"MemTotal:       1000 kB
MemFree:         100 kB
MemAvailable:    250 kB
Buffers:          50 kB
"#;

#[test]
fn parses_available_memory() {
    let info = MemInfo::parse(SAMPLE).expect("sample should parse");
    assert_eq!(info.field("Buffers"), Some(50));
    assert_eq!(info.total_kb(), 1000);
    assert_eq!(info.available_kb(), 250);
    assert_eq!(info.used_kb(), 750);
    assert!((info.used_percent() - 75.0).abs() < 1e-9);
}

#[test]
fn falls_back_to_memfree() {
    let info = MemInfo::parse(r#"MemTotal: 200 kB
MemFree: 50 kB
"#).expect("fallback sample");
    assert_eq!(info.available_kb(), 50);
    assert!((info.used_percent() - 75.0).abs() < 1e-9);
}

#[test]
fn rejects_missing_total() {
    let error = MemInfo::parse(r#"MemFree: 50 kB
"#).unwrap_err();
    assert!(error.contains("MemTotal"));
}

#[test]
fn rejects_bad_number() {
    let error = MemInfo::parse(r#"MemTotal: many kB
MemFree: 1 kB
"#).unwrap_err();
    assert!(error.contains("invalid number"));
}

#[test]
fn checks_pressure_boundaries() {
    assert_eq!(pressure_status(89.9, 90.0, 95.0), 0);
    assert_eq!(pressure_status(90.0, 90.0, 95.0), 1);
    assert_eq!(pressure_status(94.9, 90.0, 95.0), 1);
    assert_eq!(pressure_status(95.0, 90.0, 95.0), 2);
}
