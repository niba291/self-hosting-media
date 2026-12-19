use std::time::Duration;

use tokio::sync::mpsc;

const QUIET_PERIOD: Duration = Duration::from_secs(2);
const MAX_DEBOUNCE: Duration = Duration::from_secs(15);

pub(super) async fn debounce(rx: &mut mpsc::UnboundedReceiver<()>) -> bool {
    let started = tokio::time::Instant::now();
    loop {
        match tokio::time::timeout(QUIET_PERIOD, rx.recv()).await {
            Ok(Some(())) => {
                if started.elapsed() >= MAX_DEBOUNCE {
                    return true;
                }
            }
            Ok(None) => return false,
            Err(_) => return true,
        }
    }
}
