use std::{
    process::{Child, ExitStatus},
    thread,
    time::{Duration, Instant},
};

pub(super) struct TestChild(pub(super) Child);

impl TestChild {
    pub(super) fn wait(&mut self, timeout: Duration) -> Option<ExitStatus> {
        let start = Instant::now();
        loop {
            if let Some(status) = self.0.try_wait().expect("wait for docket") {
                return Some(status);
            }
            if start.elapsed() >= timeout {
                return None;
            }
            thread::sleep(Duration::from_millis(2));
        }
    }
}

impl Drop for TestChild {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(Some(_))) {
            return;
        }
        drop(self.0.kill());
        drop(self.0.wait());
    }
}
