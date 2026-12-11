//! The speed test, built in: downloads from and uploads to Cloudflare's free speed test service (speed.cloudflare.com,
//! the same one its website uses), several connections at once, about 25 seconds in all. Nothing to install, and no
//! result is sent anywhere: Porchlight measures and keeps the numbers itself. Cloudflare sees the test traffic and the
//! public address, as with any website.
//! When to run it and what happens with the result is `checks/internet.rs`.

use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const BASE: &str = "https://speed.cloudflare.com";
/// Connections at once: one connection rarely fills a fast line, a few do.
const DOWNLOAD_CONNECTIONS: usize = 6;
const UPLOAD_CONNECTIONS: usize = 4;
/// Bytes per request. Each connection keeps asking for more until the phase ends.
const DOWNLOAD_CHUNK: u64 = 25_000_000;
const UPLOAD_CHUNK: u64 = 10_000_000;
/// Each phase first runs a moment uncounted (connections start slowly), then measures.
const WARM_UP: Duration = Duration::from_secs(2);
const MEASURE: Duration = Duration::from_secs(8);
/// Small requests timed for the response time (ping) and its jitter.
const PINGS: usize = 10;

/// One speed test result.
pub struct Speed {
    pub down: f64,
    pub up: f64,
    pub ping: Option<f64>,
    pub jitter: Option<f64>,
    /// Which Cloudflare site answered ("Cloudflare, SJC": an airport code for the city).
    pub server: Option<String>,
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .user_agent("porchlight")
        .build()
        .into()
}

/// Runs the whole test (blocking; call it off the async runtime).
pub fn speed_test() -> Result<Speed, String> {
    speed_test_at(BASE)
}

/// The test against `base` (Cloudflare, or a local stand-in in the tests).
fn speed_test_at(base: &'static str) -> Result<Speed, String> {
    let (ping, jitter, server) = ping(base)?;
    let down = measure(base, DOWNLOAD_CONNECTIONS, download_worker)?;
    let up = measure(base, UPLOAD_CONNECTIONS, upload_worker)?;
    Ok(Speed {
        down,
        up,
        ping: Some(ping),
        jitter: Some(jitter),
        server,
    })
}

/// Response time: the middle of several tiny requests on one open connection, and how much they vary.
fn ping(base: &str) -> Result<(f64, f64, Option<String>), String> {
    let agent = agent();
    let url = format!("{base}/__down?bytes=0");
    let mut times = Vec::new();
    let mut server = None;
    // the first request opens the connection; it isn't counted
    for i in 0..=PINGS {
        let started = Instant::now();
        let mut response = agent.get(&url).call().map_err(|e| unreachable_text(&e))?;
        let _ = response.body_mut().read_to_vec();
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        if i == 0 {
            server = response
                .headers()
                .get("cf-ray")
                .and_then(|v| v.to_str().ok())
                .and_then(|ray| ray.rsplit('-').next())
                .map(|site| format!("Cloudflare, {site}"));
        } else {
            times.push(ms);
        }
    }
    Ok((round(median(&mut times)), round(jitter(&times)), server))
}

/// Runs `connections` workers for the warm-up and the measured time, and returns Mbps over the measured part.
type Worker = fn(&'static str, Arc<AtomicU64>, Arc<AtomicBool>) -> Result<(), String>;

fn measure(base: &'static str, connections: usize, worker: Worker) -> Result<f64, String> {
    let bytes = Arc::new(AtomicU64::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let workers: Vec<_> = (0..connections)
        .map(|_| {
            let (bytes, stop) = (bytes.clone(), stop.clone());
            std::thread::spawn(move || worker(base, bytes, stop))
        })
        .collect();
    std::thread::sleep(WARM_UP);
    let (start_bytes, started) = (bytes.load(Ordering::Relaxed), Instant::now());
    std::thread::sleep(MEASURE);
    let (end_bytes, seconds) = (bytes.load(Ordering::Relaxed), started.elapsed().as_secs_f64());
    stop.store(true, Ordering::Relaxed);
    let errors: Vec<String> = workers
        .into_iter()
        .filter_map(|w| w.join().ok())
        .filter_map(Result::err)
        .collect();
    let mbps = (end_bytes - start_bytes) as f64 * 8.0 / 1e6 / seconds;
    if mbps <= 0.0 {
        return Err(errors
            .into_iter()
            .next()
            .unwrap_or_else(|| "Nothing was transferred; try again.".into()));
    }
    Ok(round(mbps))
}

/// Downloads chunk after chunk, counting bytes as they arrive, until told to stop.
fn download_worker(base: &'static str, bytes: Arc<AtomicU64>, stop: Arc<AtomicBool>) -> Result<(), String> {
    let agent = agent();
    let url = format!("{base}/__down?bytes={DOWNLOAD_CHUNK}");
    let mut buffer = vec![0u8; 64 * 1024];
    while !stop.load(Ordering::Relaxed) {
        let mut response = agent.get(&url).call().map_err(|e| unreachable_text(&e))?;
        let mut reader = response.body_mut().with_config().limit(u64::MAX).reader();
        loop {
            if stop.load(Ordering::Relaxed) {
                return Ok(());
            }
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => {
                    bytes.fetch_add(n as u64, Ordering::Relaxed);
                }
                Err(e) => return Err(format!("The download stopped ({e}).")),
            }
        }
    }
    Ok(())
}

/// Uploads chunk after chunk of zeros, counting bytes as they are sent, until told to stop.
fn upload_worker(base: &'static str, bytes: Arc<AtomicU64>, stop: Arc<AtomicBool>) -> Result<(), String> {
    let agent = agent();
    let url = format!("{base}/__up");
    while !stop.load(Ordering::Relaxed) {
        let mut body = Zeros {
            left: UPLOAD_CHUNK,
            bytes: bytes.clone(),
            stop: stop.clone(),
        };
        agent
            .post(&url)
            .header("Content-Type", "application/octet-stream")
            .send(ureq::SendBody::from_reader(&mut body))
            .map_err(|e| unreachable_text(&e))?;
    }
    Ok(())
}

/// An upload body of zeros that counts what is sent and ends early when the test stops.
struct Zeros {
    left: u64,
    bytes: Arc<AtomicU64>,
    stop: Arc<AtomicBool>,
}

impl Read for Zeros {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.left == 0 || self.stop.load(Ordering::Relaxed) {
            return Ok(0);
        }
        let n = buffer.len().min(self.left as usize);
        buffer[..n].fill(0);
        self.left -= n as u64;
        self.bytes.fetch_add(n as u64, Ordering::Relaxed);
        Ok(n)
    }
}

fn unreachable_text(error: &ureq::Error) -> String {
    format!(
        "Couldn't reach Cloudflare's speed test ({error}). If a firewall blocks Porchlight, allow it and try again."
    )
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|a, b| a.total_cmp(b));
    values.get(values.len() / 2).copied().unwrap_or(0.0)
}

/// How much the response time varies: the average change from one request to the next.
fn jitter(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    values.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / (values.len() - 1) as f64
}

fn round(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_figures() {
        assert_eq!(median(&mut [30.0, 10.0, 20.0]), 20.0);
        assert_eq!(jitter(&[10.0, 14.0, 12.0]), 3.0);
        assert_eq!(jitter(&[10.0]), 0.0);
    }

    #[test]
    fn the_upload_body_counts_and_stops() {
        let bytes = Arc::new(AtomicU64::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let mut body = Zeros {
            left: 100,
            bytes: bytes.clone(),
            stop: stop.clone(),
        };
        let mut buffer = [1u8; 64];
        assert_eq!(body.read(&mut buffer).unwrap(), 64);
        assert!(buffer.iter().all(|b| *b == 0));
        stop.store(true, Ordering::Relaxed);
        assert_eq!(body.read(&mut buffer).unwrap(), 0, "ends when the test stops");
        assert_eq!(bytes.load(Ordering::Relaxed), 64);
    }

    /// The whole test against a stand-in server on this PC (one that answers GET /__down?bytes=N with N bytes and
    /// accepts POST /__up): `PORCHLIGHT_SPEED_BASE=http://127.0.0.1:8765 cargo test local_speed_test -- --ignored`.
    #[test]
    #[ignore = "needs a local stand-in server"]
    fn local_speed_test() {
        let base: &'static str = std::env::var("PORCHLIGHT_SPEED_BASE").unwrap().leak();
        let s = speed_test_at(base).unwrap();
        println!(
            "down {} Mbps, up {} Mbps, ping {:?} ms, jitter {:?} ms",
            s.down, s.up, s.ping, s.jitter
        );
        assert!(s.down > 0.0 && s.up > 0.0);
    }

    /// Runs a real test against Cloudflare (about 25 seconds): `cargo test real_speed_test -- --ignored --nocapture`.
    #[test]
    #[ignore = "uses the internet"]
    fn real_speed_test() {
        let s = speed_test().unwrap();
        println!(
            "down {} Mbps, up {} Mbps, ping {:?} ms, jitter {:?} ms, {:?}",
            s.down, s.up, s.ping, s.jitter, s.server
        );
        assert!(s.down > 0.0 && s.up > 0.0);
    }
}
