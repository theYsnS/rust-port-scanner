# Rust Port Scanner

[![Rust](https://img.shields.io/badge/Rust-1.75+-orange.svg?logo=rust)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

Blazing-fast asynchronous TCP port scanner written in Rust. Uses Tokio async runtime for concurrent scanning with configurable timeouts, service detection, and JSON/table output formats.

## Features

- **Async I/O**: Tokio-based concurrent scanning (1000+ ports/second)
- **Service Detection**: Banner grabbing for common services
- **Output Formats**: Table, JSON, CSV
- **CIDR Support**: Scan entire subnets
- **Configurable**: Timeout, concurrency, port ranges
- **Color Output**: Terminal colors for severity highlighting

## Installation

```bash
git clone https://github.com/theYsnS/rust-port-scanner.git
cd rust-port-scanner
cargo build --release
```

## Usage

```bash
# Scan common ports
./target/release/portscan 192.168.1.1

# Scan port range
./target/release/portscan 192.168.1.1 -p 1-10000

# JSON output
./target/release/portscan 192.168.1.1 --format json

# Fast scan with high concurrency
./target/release/portscan 192.168.1.1 -c 2000 -t 500
```

## License

MIT License - see [LICENSE](LICENSE) for details.
