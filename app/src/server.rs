//! zack's server inside the app.

use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use zack_engine::Engine;

/// The running server. It lives on a thread of its own.
pub struct Server {
    pub port: u16,
    stop: tokio::sync::watch::Sender<bool>,
    done: Mutex<mpsc::Receiver<()>>,
}

impl Server {
    /// Open the profile and serve it; returns once the port answers.
    pub fn start(updater: Arc<dyn zack_web::update::Updater>) -> Result<Self, String> {
        let (stop, stopping) = tokio::sync::watch::channel(false);
        let (up_tx, up) = mpsc::channel::<Result<u16, String>>();
        let (done_tx, done) = mpsc::channel();
        let run = move || {
            let failed = up_tx.clone();
            let res = (|| {
                let engine = Arc::new(Engine::open_default().map_err(|e| e.message)?);
                take_over(&engine);
                let rt = tokio::runtime::Builder::new_current_thread().enable_all().build();
                let rt = rt.map_err(|e| e.to_string())?;
                let mut opts = zack_cli::server_options(engine.clone());
                opts.updater = Some(updater);
                // Another program can take the port between finding it free and using it (several
                // start when the user logs in): then look again.
                for attempt in 1.. {
                    let mut opts = opts.clone();
                    opts.overrides.port = Some(free_port(engine.server_config().port)?);
                    // Found by CLI calls, which then run in here. Removed again when this ends.
                    let mut registration = None;
                    let listening = |port| {
                        registration = Some(zack_cli::register(&engine, port));
                        let _ = up_tx.send(Ok(port));
                    };
                    let mut stopping = stopping.clone();
                    let stop = async move {
                        let _ = stopping.wait_for(|s| *s).await;
                    };
                    let served = zack_web::serve(engine.clone(), opts, stop, listening, |_, _| {});
                    match rt.block_on(Box::pin(served)) {
                        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse && attempt < 10 => {
                            std::thread::sleep(Duration::from_millis(50 * attempt));
                        }
                        done => return done.map_err(|e| e.to_string()),
                    }
                }
                unreachable!("the last attempt returns")
            })();
            if let Err(e) = res {
                tracing::error!("server: {e}");
                let _ = failed.send(Err(e));
            }
            let _ = done_tx.send(());
        };
        std::thread::Builder::new()
            .name("zack".into())
            .stack_size(zack_cli::STACK)
            .spawn(run)
            .map_err(|e| e.to_string())?;
        let port = up.recv_timeout(Duration::from_secs(60)).map_err(|_| "zack didn't start in time".to_string())??;
        Ok(Self { port, stop, done: Mutex::new(done) })
    }

    pub fn stop(&self) {
        let _ = self.stop.send(true);
        // Returns at once when it already stopped (the sender is gone).
        let _ = self.done.lock().unwrap_or_else(|p| p.into_inner()).recv_timeout(Duration::from_secs(10));
    }
}

/// A `zack serve` running on this profile (started at login, or by hand) steps aside, so there
/// is one server, of this version. If it can't (an older zack), both run.
fn take_over(engine: &Engine) {
    let Some(port) = zack_cli::running_port(engine.paths()) else { return };
    let Ok(token) = engine.web_token() else { return };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_millis(300)))
        .timeout_global(Some(Duration::from_secs(5)))
        .build()
        .into();
    let asked = agent.post(&format!("http://127.0.0.1:{port}/api/shutdown")).header("x-zack", &token).send_empty();
    if let Err(e) = asked {
        tracing::info!("no server to take over on port {port}: {e}");
        return;
    }
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(8)
        && TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok()
    {
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// The configured port, or another when something else uses it. zack uses three in a row.
fn free_port(preferred: u16) -> Result<u16, String> {
    let free = |p: u16| TcpListener::bind((Ipv4Addr::LOCALHOST, p)).is_ok();
    if free(preferred) {
        return Ok(preferred);
    }
    (1..=20)
        .filter_map(|i| preferred.checked_add(i * 10))
        .find(|p| p.checked_add(2).is_some() && (*p..=p + 2).all(free))
        .ok_or_else(|| format!("no free port near {preferred}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_port_when_taken() {
        let taken = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let p = taken.local_addr().unwrap().port().min(65_000);
        let got = free_port(p).unwrap();
        assert!(got >= p);
        if p == taken.local_addr().unwrap().port() {
            assert_ne!(got, p);
        }
    }
}
