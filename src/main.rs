use clap::Parser;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;
use colored::Colorize;

mod scanner;
mod services;

#[derive(Parser)]
#[command(name = "portscan", about = "Fast async TCP port scanner")]
struct Args {
    /// Target IP address
    target: String,

    /// Port range (e.g., 1-1024)
    #[arg(short, long, default_value = "1-1024")]
    ports: String,

    /// Timeout in milliseconds
    #[arg(short, long, default_value = "1000")]
    timeout: u64,

    /// Max concurrent connections
    #[arg(short, long, default_value = "500")]
    concurrency: usize,

    /// Output format (table, json, csv)
    #[arg(short, long, default_value = "table")]
    format: String,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    let (start, end) = parse_port_range(&args.ports);

    println!("{}", format!("Scanning {} (ports {}-{})", args.target, start, end).cyan());
    println!("{}", format!("Concurrency: {}, Timeout: {}ms", args.concurrency, args.timeout).dimmed());
    println!();

    let results = scanner::scan(
        &args.target,
        start,
        end,
        Duration::from_millis(args.timeout),
        args.concurrency,
    ).await;

    match args.format.as_str() {
        "json" => {
            let json = serde_json::to_string_pretty(&results).unwrap();
            println!("{}", json);
        }
        "csv" => {
            println!("port,state,service,banner");
            for r in &results {
                println!("{},{},{},{}", r.port, r.state, r.service, r.banner);
            }
        }
        _ => {
            println!("{:<8} {:<10} {:<15} {}", "PORT", "STATE", "SERVICE", "BANNER");
            println!("{}", "-".repeat(60));
            for r in &results {
                let line = format!("{:<8} {:<10} {:<15} {}", r.port, r.state, r.service, r.banner);
                println!("{}", line.green());
            }
        }
    }

    println!("\n{}", format!("{} open ports found", results.len()).bold());
}

fn parse_port_range(range: &str) -> (u16, u16) {
    let parts: Vec<&str> = range.split('-').collect();
    if parts.len() == 2 {
        let start = parts[0].parse().unwrap_or(1);
        let end = parts[1].parse().unwrap_or(1024);
        (start, end)
    } else {
        (1, 1024)
    }
}
