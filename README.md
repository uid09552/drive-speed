# diskspeed

A fast, lightweight CLI tool to benchmark disk and USB read/write speeds.

## Features

- **Sequential write & read benchmarks** with configurable data size and block size
- **Multiple iterations** with min/max/average summary
- **Page cache bypass** on Linux via `posix_fadvise` for accurate read results
- **Cross-platform** — Linux, macOS, and Windows
- **Zero-config** — sensible defaults, just point it at a directory

## Installation

### Download a Release

Grab the latest binary from the [Releases](../../releases) page:

| Platform | File |
|---|---|
| Linux (x86_64) | `diskspeed-linux-amd64` |
| Linux (ARM64) | `diskspeed-linux-arm64` |
| macOS (x86_64) | `diskspeed-macos-amd64` |
| macOS (ARM64) | `diskspeed-macos-arm64` |
| Windows (x86_64) | `diskspeed-windows-amd64.exe` |

Make the binary executable (Linux/macOS):

```bash
chmod +x diskspeed-linux-amd64
```

### Build from Source

```bash
git clone https://github.com/<you>/speedtest.git
cd speedtest
cargo build --release
./target/release/diskspeed --help
```

### Cross-Compile with Make

```bash
make install-cross   # add Rust targets
make                 # builds Linux + Windows binaries into dist/
```

## Usage

```
diskspeed [OPTIONS] <PATH>
```

**Arguments:**

| Argument | Description |
|---|---|
| `<PATH>` | Directory or mount point to test (must be writable) |

**Options:**

| Option | Default | Description |
|---|---|---|
| `-s, --size <SIZE>` | `256M` | Total data to write/read per iteration (supports `K`, `M`, `G` suffixes) |
| `-b, --block-size <SIZE>` | `4K` | Block size for I/O operations (supports `K`, `M` suffixes) |
| `-i, --iterations <N>` | `3` | Number of iterations per test |
| `--no-write` | — | Skip the write test |
| `--no-read` | — | Skip the read test |
| `-h, --help` | — | Print help |
| `-V, --version` | — | Print version |

### Examples

Benchmark the current directory with defaults (256 MiB, 4 KiB blocks, 3 iterations):

```bash
diskspeed .
```

Test a USB mount point with 1 GiB of data and 1 MiB blocks:

```bash
diskspeed /media/usb --size 1G --block-size 1M
```

Run 5 iterations on a Windows drive:

```bash
diskspeed.exe D:\ --size 512M --iterations 5
```

Only measure read speed (requires an existing test file or omit `--no-write`):

```bash
diskspeed /mnt/ssd --no-write
```

### Sample Output

```
╔══════════════════════════════════════════════════╗
║            Disk Speed Benchmark Tool            ║
╚══════════════════════════════════════════════════╝

  Target:       /mnt/ssd
  Total size:   256 MiB
  Block size:   4 KiB
  Iterations:   3

── Write Test ──────────────────────────────────────
  Iteration 1/3 ... 512.34 MiB/s (0.50s)
  Iteration 2/3 ... 518.72 MiB/s (0.49s)
  Iteration 3/3 ... 505.11 MiB/s (0.51s)

── Read Test ───────────────────────────────────────
  Iteration 1/3 ... 1024.56 MiB/s (0.25s)
  Iteration 2/3 ... 1031.20 MiB/s (0.25s)
  Iteration 3/3 ... 1018.89 MiB/s (0.25s)

── Summary ─────────────────────────────────────────
  Write Speed:
    Average:  512.06 MiB/s
    Min:      505.11 MiB/s
    Max:      518.72 MiB/s

  Read Speed:
    Average:  1024.88 MiB/s
    Min:      1018.89 MiB/s
    Max:      1031.20 MiB/s

────────────────────────────────────────────────────
```

## How It Works

1. A temporary file (`.diskspeed_benchmark_tmp`) is created in the target directory.
2. **Write test** — the file is filled sequentially with the specified total size of data, using the given block size, then `fsync`'d to ensure data hits disk.
3. **Read test** — on Linux, the page cache is dropped via `posix_fadvise(POSIX_FADV_DONTNEED)` so reads come from the device, not RAM. The file is then read sequentially.
4. The temporary file is cleaned up automatically when the program exits.

## Releasing

Push a `v*` tag to trigger the CI pipeline, which builds binaries for all platforms and creates a GitHub Release:

```bash
git tag v0.1.0
git push --tags
```

## License

This project is licensed under the [MIT License](LICENSE).
