use std::{io::Write, sync::{Arc, atomic::{AtomicBool, Ordering}}, thread::{self, JoinHandle}, time::{Duration, Instant}};

///
/// If maximum test duration is exceeded - the process is terminated with exit code 70,
/// and the name of the test is printed to stderr
pub struct TestDuration {
    dbg: String,
    test_name: String,
    duration: Duration,
    exit: Arc<AtomicBool>,
}
///
///
impl TestDuration {
    ///
    /// If maximum test duration is exceeded - exiting testing process with error code 70
    /// - parent: String - name of the parent entity
    /// - duration - maximum test duration
    pub fn new(parent: impl Into<String>, duration: Duration) -> Self {
        // In the test harness (libtest / nextest) the name of the thread is the full name of the test
        let test_name = thread::current().name().unwrap_or("<unknown>").to_string();
        Self {
            dbg: format!("{}/TestDuration", parent.into()),
            test_name,
            duration,
            exit: Arc::new(AtomicBool::new(false)),
        }
    }
    ///
    /// The countdown begins, exiting process with error code 70 if duration exceeded
    pub fn run(&self) -> Result<JoinHandle<()>, std::io::Error> {
        let dbg = self.dbg.clone();
        let test_name = self.test_name.clone();
        let exit = self.exit.clone();
        let duration = self.duration;
        thread::Builder::new().name(format!("{dbg}.run")).spawn(move || {
            let timer = Instant::now();
            loop {
                if exit.load(Ordering::SeqCst) {
                    break;
                }
                thread::sleep(Duration::from_millis(100));
                if exit.load(Ordering::SeqCst) {
                    break;
                }
                if timer.elapsed() > duration {
                    let msg = format!(
                        "\n{dbg}.run | Test '{test_name}' exceeded maximum duration ({duration:?}) - terminating process, exit code 70\n"
                    );
                    log::error!("{msg}");
                    // libtest captures print!/println!/eprintln! macros, so write to stderr directly
                    let _ = std::io::stderr().write_all(msg.as_bytes());
                    std::process::exit(70);
                }
            }
        })
    }
    ///
    /// Normal completion, must be called before the duration has expired
    pub fn exit(&self) {
        self.exit.store(true, Ordering::SeqCst);
    }
}
