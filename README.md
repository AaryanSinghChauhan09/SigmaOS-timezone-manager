# SigmaOS-timezone-manager

> System timezone management for SigmaOS

Validates zone names against the zoneinfo database and applies the
Debian `/etc/localtime` + `/etc/timezone` layout — the SigmaOS equivalent
of `timedatectl set-timezone` / `dpkg-reconfigure tzdata`.

## Details

- **Kind:** binary (`sigmaos_timezone_manager`, module `zoneinfo`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-timezone-manager <list|set|current|zones|add|unset> [zone] [path]
sigmaos-timezone-manager --root DIR --zoneinfo DIR --etc DIR
sigmaos-timezone-manager --help
```

`--root`/`--zoneinfo`/`--etc` allow testing against a scratch filesystem
layout without touching the live system.

## See Also

- [SigmaOS-locale-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-locale-manager)
- [SigmaOS-system-etc](https://github.com/AaryanSinghChauhan09/SigmaOS-system-etc)
