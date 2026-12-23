//! The speed test, built in: downloads from and uploads to a Speedtest server (the servers Ookla's speedtest.net
//! uses, most of them run by internet providers near you), several connections at once, about 25 seconds in all.
//! Porchlight talks to the server itself with plain web requests, as open-source clients such as speedtest-go do:
//! no Ookla program, nothing to install, and no result is sent anywhere. The server sees the test traffic and the
//! public address, as with any website. The server is the one of the nearest few that answers fastest.
//! When to run it and what happens with the result is `checks/internet.rs`.

use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::Deserialize;

/// speedtest.net's public list of servers near the asking address, those that answer over HTTPS.
const SERVER_LIST: &str = "https://www.speedtest.net/api/js/servers?engine=js&limit=10&https_functional=true";
/// Of the list, how many of the nearest are timed, and how many of the quickest of those get a short download try:
/// a nearby server is not always a fast one (some top out at 1 Gbps).
const CANDIDATES: usize = 6;
const TRIED: usize = 3;
const TRY_WARM_UP: Duration = Duration::from_millis(500);
const TRY_MEASURE: Duration = Duration::from_millis(1500);
/// How long a server may take to answer one tiny request while picking the nearest.
const PICK_TIMEOUT: Duration = Duration::from_secs(2);
/// Connections at once: one connection rarely fills a fast line, a few do.
/// One connection reaches a few hundred Mbps; multi-gigabit lines need more.
const DOWNLOAD_CONNECTIONS: usize = 16;
const UPLOAD_CONNECTIONS: usize = 8;
/// Bytes per download request. Each connection keeps asking for more until the phase ends.
const DOWNLOAD_CHUNK: u64 = 25_000_000;
/// Bytes per upload request. Uploads count only once the server confirms it received them, so each should finish
/// soon.
const UPLOAD_CHUNK: u64 = 4_000_000;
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
    /// Which server answered: its provider and city, for example "AT&T, San Diego, CA".
    pub server: Option<String>,
}

/// One entry of speedtest.net's server list.
#[derive(Deserialize, Clone, Debug)]
struct Server {
    /// "host:port"
    host: String,
    /// The city, for example "San Diego, CA".
    name: String,
    /// Who runs it, usually an internet provider.
    sponsor: String,
    /// Kilometres from the asking address, as the list works it out.
    distance: f64,
}

impl Server {
    fn url(&self, path: &str) -> String {
        format!("https://{}/{path}", self.host)
    }
}

/// The three endpoints every Speedtest server answers.
const PING_PATH: &str = "speedtest/latency.txt";
const UPLOAD_PATH: &str = "speedtest/upload.php";

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .user_agent("porchlight")
        .build()
        .into()
}

/// Runs the whole test (blocking; call it off the async runtime).
pub fn speed_test() -> Result<Speed, String> {
    let servers: Vec<Server> = agent(Duration::from_secs(15))
        .get(SERVER_LIST)
        .call()
        .and_then(|mut r| r.body_mut().read_json())
        .map_err(|e| format!("Couldn't get the list of speed test servers ({e}). {FIREWALL}"))?;
    let mut servers = servers;
    servers.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    servers.truncate(CANDIDATES);
    let quickest = by_response_time(servers);
    if quickest.is_empty() {
        return Err(format!("No speed test server answered. {FIREWALL}"));
    }
    speed_test_on(fastest(quickest))
}

/// The test against one server (a public one, or a local stand-in in the tests).
fn speed_test_on(server: Server) -> Result<Speed, String> {
    let server: &'static Server = Box::leak(Box::new(server));
    let (ping, jitter) = ping(server)?;
    let down = measure(server, DOWNLOAD_CONNECTIONS, download_worker, WARM_UP, MEASURE)?;
    let up = measure_upload(server)?;
    Ok(Speed {
        down,
        up,
        ping: Some(ping),
        jitter: Some(jitter),
        server: Some(format!("{}, {}", server.sponsor, server.name)),
    })
}

/// The servers that answered one tiny request, quickest first, all asked at once.
fn by_response_time(servers: Vec<Server>) -> Vec<Server> {
    let timed: Vec<_> = servers
        .into_iter()
        .map(|s| {
            std::thread::spawn(move || {
                let a = agent(PICK_TIMEOUT);
                let url = s.url(PING_PATH);
                // the first request opens the connection; the second is the one timed
                a.get(&url).call().ok()?;
                let started = Instant::now();
                a.get(&url).call().ok()?;
                Some((started.elapsed(), s))
            })
        })
        .collect();
    let mut answered: Vec<_> = timed.into_iter().filter_map(|t| t.join().ok().flatten()).collect();
    answered.sort_by_key(|(time, _)| *time);
    answered.into_iter().map(|(_, s)| s).collect()
}

/// Of the quickest few servers, the one that downloads fastest in a short try. `quickest` is not empty.
fn fastest(quickest: Vec<Server>) -> Server {
    let mut best: Option<(f64, Server)> = None;
    for server in quickest.into_iter().take(TRIED) {
        let leaked: &'static Server = Box::leak(Box::new(server.clone()));
        let mbps = measure(leaked, DOWNLOAD_CONNECTIONS, download_worker, TRY_WARM_UP, TRY_MEASURE).unwrap_or(0.0);
        if best.as_ref().is_none_or(|(b, _)| mbps > *b) {
            best = Some((mbps, server));
        }
    }
    best.map(|(_, s)| s).expect("quickest is not empty")
}

/// Response time: the middle of several tiny requests on one open connection, and how much they vary.
fn ping(server: &Server) -> Result<(f64, f64), String> {
    let agent = agent(Duration::from_secs(30));
    let url = server.url(PING_PATH);
    let mut times = Vec::new();
    // the first request opens the connection; it isn't counted
    for i in 0..=PINGS {
        let started = Instant::now();
        let mut response = agent.get(&url).call().map_err(|e| unreachable_text(&e))?;
        let _ = response.body_mut().read_to_vec();
        if i > 0 {
            times.push(started.elapsed().as_secs_f64() * 1000.0);
        }
    }
    Ok((round(median(&mut times)), round(jitter(&times))))
}

/// Runs `connections` workers for the warm-up and the measured time, and returns Mbps over the measured part.
type Worker = fn(&'static Server, Arc<AtomicU64>, Arc<AtomicBool>) -> Result<(), String>;

fn measure(
    server: &'static Server,
    connections: usize,
    worker: Worker,
    warm_up: Duration,
    length: Duration,
) -> Result<f64, String> {
    let bytes = Arc::new(AtomicU64::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let workers: Vec<_> = (0..connections)
        .map(|_| {
            let (bytes, stop) = (bytes.clone(), stop.clone());
            std::thread::spawn(move || worker(server, bytes, stop))
        })
        .collect();
    std::thread::sleep(warm_up);
    let (start_bytes, started) = (bytes.load(Ordering::Relaxed), Instant::now());
    std::thread::sleep(length);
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
fn download_worker(server: &'static Server, bytes: Arc<AtomicU64>, stop: Arc<AtomicBool>) -> Result<(), String> {
    let agent = agent(Duration::from_secs(30));
    let url = server.url(&format!("download?size={DOWNLOAD_CHUNK}"));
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

/// One finished upload request: when it started and ended, and how many bytes it carried.
type Upload = (Instant, Instant, u64);

/// Upload speed. Bytes handed to Windows are buffered before they leave the PC, so counting them as they are written
/// runs ahead of the real speed. Instead each request counts only once the server has answered it, spread evenly over
/// its own duration, and only the part inside the measured window counts.
fn measure_upload(server: &'static Server) -> Result<f64, String> {
    let stop = Arc::new(AtomicBool::new(false));
    let workers: Vec<_> = (0..UPLOAD_CONNECTIONS)
        .map(|_| {
            let stop = stop.clone();
            std::thread::spawn(move || upload_worker(server, stop))
        })
        .collect();
    std::thread::sleep(WARM_UP);
    let from = Instant::now();
    std::thread::sleep(MEASURE);
    let to = Instant::now();
    stop.store(true, Ordering::Relaxed);
    let mut uploads = Vec::new();
    let mut errors = Vec::new();
    for w in workers {
        match w.join() {
            Ok((done, error)) => {
                uploads.extend(done);
                errors.extend(error);
            }
            Err(_) => errors.push("The upload stopped unexpectedly.".into()),
        }
    }
    let mbps = counted_bytes(&uploads, from, to) * 8.0 / 1e6 / (to - from).as_secs_f64();
    if mbps <= 0.0 {
        return Err(errors
            .into_iter()
            .next()
            .unwrap_or_else(|| "Nothing was uploaded; try again.".into()));
    }
    Ok(round(mbps))
}

/// The bytes of finished uploads that fall inside `from..to`, each spread evenly over its own duration.
fn counted_bytes(uploads: &[Upload], from: Instant, to: Instant) -> f64 {
    uploads
        .iter()
        .map(|&(start, end, bytes)| {
            let length = (end - start).as_secs_f64();
            let overlap = (end.min(to).saturating_duration_since(start.max(from))).as_secs_f64();
            if length > 0.0 {
                bytes as f64 * overlap / length
            } else {
                0.0
            }
        })
        .sum()
}

/// Uploads chunk after chunk of zeros until told to stop; the request in flight then finishes so it still counts.
fn upload_worker(server: &'static Server, stop: Arc<AtomicBool>) -> (Vec<Upload>, Option<String>) {
    let agent = agent(Duration::from_secs(30));
    let url = server.url(UPLOAD_PATH);
    let body = vec![0u8; UPLOAD_CHUNK as usize];
    let mut done = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        let start = Instant::now();
        let sent = agent
            .post(&url)
            .header("Content-Type", "application/octet-stream")
            .send(&body[..]);
        match sent {
            Ok(mut response) => {
                let _ = response.body_mut().read_to_vec();
                done.push((start, Instant::now(), UPLOAD_CHUNK));
            }
            Err(e) => return (done, Some(unreachable_text(&e))),
        }
    }
    (done, None)
}

const FIREWALL: &str = "If a firewall blocks Porchlight, allow it and try again.";

fn unreachable_text(error: &ureq::Error) -> String {
    if matches!(error, ureq::Error::StatusCode(429)) {
        return "The speed test server asked to slow down. The next scheduled test tries again.".into();
    }
    format!("Couldn't reach the speed test server ({error}). {FIREWALL}")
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
    fn uploads_count_only_inside_the_window() {
        let t = Instant::now();
        let s = |secs: u64| t + Duration::from_secs(secs);
        let uploads = [
            (s(0), s(2), 2_000),   // half inside: 1000
            (s(2), s(4), 2_000),   // all inside
            (s(9), s(11), 2_000),  // half inside: 1000
            (s(12), s(14), 2_000), // after the window
        ];
        assert_eq!(counted_bytes(&uploads, s(1), s(10)), 4_000.0);
    }

    #[test]
    fn reads_the_server_list() {
        let json = r#"[{"url":"http://a.example:8080/speedtest/upload.php","name":"Fresno, CA","sponsor":"Example Net",
            "id":"1","distance":7,"host":"a.example:8080"}]"#;
        let list: Vec<Server> = serde_json::from_str(json).unwrap();
        assert_eq!(list[0].url(PING_PATH), "https://a.example:8080/speedtest/latency.txt");
        assert_eq!(list[0].distance, 7.0);
    }

    /// Runs a real test against the nearest Speedtest server (about 25 seconds): `cargo test real_speed_test -- --ignored --nocapture`.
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
