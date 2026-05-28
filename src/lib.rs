pub mod meminfo;

pub fn pressure_status(used_percent: f64, warn: f64, crit: f64) -> i32 {
    if used_percent >= crit {
        2
    } else if used_percent >= warn {
        1
    } else {
        0
    }
}
