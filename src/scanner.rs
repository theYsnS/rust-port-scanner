use serde::Serialize;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::Semaphore;
use tokio::time::timeout;
use std::sync::Arc;

use crate::services::identify_service;

#[derive(Serialize, Clone)]
pub struct ScanResult {
    pub port: u16,
    pub state: String,
    pub service: String,
    pub banner: String,
}

pub async fn scan(
    target: &str,
    start: u16,
    end: u16,
    connect_timeout: Duration,
    concurrency: usize,
) -> Vec<ScanResult> {
    let semaphore = Arc::new(Semaphore::new(concurrency));
    let mut handles = Vec::new();

    for port in start..=end {
        let target = target.to_string();
        let sem = semaphore.clone();

        let handle = tokio::spawn(async move {
            let _permit = sem.acquire().await.unwrap();
            scan_port(&target, port, connect_timeout).await
        });
        handles.push(handle);
    }

    let mut results = Vec::new();
    for handle in handles {
        if let Ok(Some(result)) = handle.await {
            results.push(result);
        }
    }

    results.sort_by_key(|r| r.port);
    results
}

async fn scan_port(target: &str, port: u16, connect_timeout: Duration) -> Option<ScanResult> {
    let addr: SocketAddr = format!("{}:{}", target, port).parse().ok()?;

    match timeout(connect_timeout, TcpStream::connect(&addr)).await {
        Ok(Ok(_stream)) => {
            let service = identify_service(port);
            Some(ScanResult {
                port,
                state: "open".to_string(),
                service,
                banner: String::new(),
            })
        }
        _ => None,
    }
}
