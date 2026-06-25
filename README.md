# meminfo-report

Small Rust CLI that reads `/proc/meminfo` and reports memory pressure against a warning and a critical threshold. It is meant for quick checks in shell scripts: the human-readable line is optional, the exit code is the useful part.

## Quick start

```sh
cargo run -- --warn 90
```

Sample output:

```text
memory used: 92.4% (warn 90%, crit 95%)
total: 16301200 kB, available: 1237120 kB, used: 15064080 kB
```

If you only need the status code, add `--quiet`.

## Options

| Flag | Default | Meaning |
| --- | --- | --- |
| `--warn PERCENT` | `90` | Warning threshold. Reaching it returns exit code 1. |
| `--crit PERCENT` | `95` | Critical threshold. Reaching it returns exit code 2. |
| `--meminfo PATH` | `/proc/meminfo` | Read a saved meminfo file instead of the live one. |
| `--quiet` | off | Suppress the report and use only the exit code. |
| `-h`, `--help` | | Print usage and exit. |

Thresholds must be between 0 and 100, and `--warn` must not be greater than `--crit`.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Used memory is below the warning threshold. |
| `1` | Used memory reached the warning threshold. |
| `2` | Used memory reached the critical threshold. |
| `3` | The meminfo file could not be read or parsed. |
| `4` | The command line was invalid. |

The percentage is `(MemTotal - MemAvailable) / MemTotal`. If `MemAvailable` is missing, the tool falls back to `MemFree`.

## Examples

Use it in a shell check:

```sh
if cargo run --quiet -- --warn 85 --crit 95; then
    echo "memory is fine"
else
    echo "memory pressure: exit $?"
fi
```

Try a saved sample file while learning the parser:

```sh
cargo run -- --meminfo /tmp/meminfo.txt --warn 75
```

## Tests

```sh
cargo test
```

The parser tests use small meminfo snippets. The threshold tests check the exact boundary values, because off-by-one mistakes are easy to make here.
