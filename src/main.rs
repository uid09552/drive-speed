use clap::Parser;
use humansize::{format_size, BINARY};
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::Instant;

#[cfg(target_os = "linux")]
use std::os::unix::io::AsRawFd;

/// A CLI tool to benchmark disk/USB read and write speeds
#[derive(Parser, Debug)]
#[command(name = "diskspeed", version, about)]
struct Args {
    /// Directory or mount point to test (must be writable)
    #[arg(value_name = "PATH")]
    path: PathBuf,

    /// Total size of data to write/read (in bytes). Supports K, M, G suffixes.
    #[arg(short, long, default_value = "256M")]
    size: String,

    /// Block size for I/O operations (in bytes). Supports K, M suffixes.
    #[arg(short, long, default_value = "4K")]
    block_size: String,

    /// Number of iterations to run for each test
    #[arg(short, long, default_value_t = 3)]
    iterations: u32,

    /// Skip the write test
    #[arg(long)]
    no_write: bool,

    /// Skip the read test
    #[arg(long)]
    no_read: bool,
}

fn parse_size(s: &str) -> Result<u64, String> {
    let s = s.trim();
    let (num_part, multiplier) = if s.ends_with('G') || s.ends_with('g') {
        (&s[..s.len() - 1], 1_073_741_824u64)
    } else if s.ends_with('M') || s.ends_with('m') {
        (&s[..s.len() - 1], 1_048_576u64)
    } else if s.ends_with('K') || s.ends_with('k') {
        (&s[..s.len() - 1], 1024u64)
    } else {
        (s, 1u64)
    };

    let num: f64 = num_part
        .parse()
        .map_err(|_| format!("Invalid size: '{}'", s))?;

    if num <= 0.0 {
        return Err(format!("Size must be positive: '{}'", s));
    }

    Ok((num * multiplier as f64) as u64)
}

struct BenchmarkResult {
    speed_mbps: f64,
    duration_secs: f64,
}

fn run_write_benchmark(
    file_path: &PathBuf,
    total_size: u64,
    block_size: u64,
) -> Result<BenchmarkResult, String> {
    let block = vec![0xAA_u8; block_size as usize];
    let mut file = fs::File::create(file_path).map_err(|e| format!("Failed to create file: {}", e))?;

    let mut written: u64 = 0;
    let start = Instant::now();

    while written < total_size {
        let to_write = std::cmp::min(block_size, total_size - written);
        file.write_all(&block[..to_write as usize])
            .map_err(|e| format!("Write error: {}", e))?;
        written += to_write;
    }

    file.sync_all()
        .map_err(|e| format!("Sync error: {}", e))?;

    let duration = start.elapsed();
    let duration_secs = duration.as_secs_f64();
    let speed_bytes_per_sec = total_size as f64 / duration_secs;
    let speed_mbps = speed_bytes_per_sec / (1024.0 * 1024.0);

    Ok(BenchmarkResult {
        speed_mbps,
        duration_secs,
    })
}

fn run_read_benchmark(
    file_path: &PathBuf,
    total_size: u64,
    block_size: u64,
) -> Result<BenchmarkResult, String> {
    // Drop page cache for more accurate read results (Linux only)
    #[cfg(target_os = "linux")]
    {
        let posix_fadvise = unsafe {
            libc::posix_fadvise(
                fs::File::open(file_path).unwrap().as_raw_fd(),
                0,
                total_size as i64,
                libc::POSIX_FADV_DONTNEED,
            )
        };
        if posix_fadvise != 0 {
            eprintln!("Warning: Could not drop page cache (posix_fadvise returned {}). Read speeds may be inflated.", posix_fadvise);
        }
    }

    let mut file = fs::File::open(file_path).map_err(|e| format!("Failed to open file: {}", e))?;
    let mut buffer = vec![0u8; block_size as usize];
    let mut read_bytes: u64 = 0;

    let start = Instant::now();

    loop {
        let n = file
            .read(&mut buffer)
            .map_err(|e| format!("Read error: {}", e))?;
        if n == 0 {
            break;
        }
        read_bytes += n as u64;
    }

    let duration = start.elapsed();
    let duration_secs = duration.as_secs_f64();
    let speed_bytes_per_sec = read_bytes as f64 / duration_secs;
    let speed_mbps = speed_bytes_per_sec / (1024.0 * 1024.0);

    Ok(BenchmarkResult {
        speed_mbps,
        duration_secs,
    })
}

fn main() {
    let args = Args::parse();

    // Validate path exists
    if !args.path.exists() {
        eprintln!("Error: Path '{}' does not exist.", args.path.display());
        std::process::exit(1);
    }

    // If path is a file, use its parent directory
    let test_dir = if args.path.is_file() {
        args.path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        args.path.clone()
    };

    // Parse sizes
    let total_size = match parse_size(&args.size) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error parsing --size: {}", e);
            std::process::exit(1);
        }
    };

    let block_size = match parse_size(&args.block_size) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error parsing --block-size: {}", e);
            std::process::exit(1);
        }
    };

    if block_size > total_size {
        eprintln!("Error: Block size cannot be larger than total size.");
        std::process::exit(1);
    }

    // Print configuration
    println!("╔══════════════════════════════════════════════════╗");
    println!("║            Disk Speed Benchmark Tool            ║");
    println!("╚══════════════════════════════════════════════════╝");
    println!();
    println!("  Target:       {}", args.path.display());
    println!("  Total size:   {}", format_size(total_size, BINARY));
    println!("  Block size:   {}", format_size(block_size, BINARY));
    println!("  Iterations:   {}", args.iterations);
    println!();

    // Create temp file path
    let test_file = test_dir.join(".diskspeed_benchmark_tmp");

    // Cleanup on drop
    let _cleanup = scopeguard::guard((), |_| {
        let _ = fs::remove_file(&test_file);
    });

    let mut write_results: Vec<BenchmarkResult> = Vec::new();
    let mut read_results: Vec<BenchmarkResult> = Vec::new();

    // Run write benchmark
    if !args.no_write {
        println!("── Write Test ──────────────────────────────────────");
        for i in 1..=args.iterations {
            print!("  Iteration {}/{} ... ", i, args.iterations);
            std::io::stdout().flush().ok();

            match run_write_benchmark(&test_file, total_size, block_size) {
                Ok(result) => {
                    println!("{:.2} MiB/s ({:.2}s)", result.speed_mbps, result.duration_secs);
                    write_results.push(result);
                }
                Err(e) => {
                    println!("FAILED");
                    eprintln!("  Error: {}", e);
                }
            }
        }
        println!();
    }

    // Run read benchmark
    if !args.no_read {
        // Ensure the test file exists for reading
        if !test_file.exists() && args.no_write {
            eprintln!("Error: Cannot run read test without a file. Run write test first or remove --no-write.");
            std::process::exit(1);
        }

        println!("── Read Test ───────────────────────────────────────");
        for i in 1..=args.iterations {
            print!("  Iteration {}/{} ... ", i, args.iterations);
            std::io::stdout().flush().ok();

            match run_read_benchmark(&test_file, total_size, block_size) {
                Ok(result) => {
                    println!("{:.2} MiB/s ({:.2}s)", result.speed_mbps, result.duration_secs);
                    read_results.push(result);
                }
                Err(e) => {
                    println!("FAILED");
                    eprintln!("  Error: {}", e);
                }
            }
        }
        println!();
    }

    // Print summary
    println!("── Summary ─────────────────────────────────────────");

    if !write_results.is_empty() {
        let avg_write: f64 = write_results.iter().map(|r| r.speed_mbps).sum::<f64>()
            / write_results.len() as f64;
        let max_write = write_results
            .iter()
            .map(|r| r.speed_mbps)
            .fold(f64::NEG_INFINITY, f64::max);
        let min_write = write_results
            .iter()
            .map(|r| r.speed_mbps)
            .fold(f64::INFINITY, f64::min);

        println!("  Write Speed:");
        println!("    Average:  {:.2} MiB/s", avg_write);
        println!("    Min:      {:.2} MiB/s", min_write);
        println!("    Max:      {:.2} MiB/s", max_write);
        println!();
    }

    if !read_results.is_empty() {
        let avg_read: f64 = read_results.iter().map(|r| r.speed_mbps).sum::<f64>()
            / read_results.len() as f64;
        let max_read = read_results
            .iter()
            .map(|r| r.speed_mbps)
            .fold(f64::NEG_INFINITY, f64::max);
        let min_read = read_results
            .iter()
            .map(|r| r.speed_mbps)
            .fold(f64::INFINITY, f64::min);

        println!("  Read Speed:");
        println!("    Average:  {:.2} MiB/s", avg_read);
        println!("    Min:      {:.2} MiB/s", min_read);
        println!("    Max:      {:.2} MiB/s", max_read);
        println!();
    }

    println!("────────────────────────────────────────────────────");
}
