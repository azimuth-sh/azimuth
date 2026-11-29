//! The adapter's one duty when it is asked to stop: write no report and exit. The signal reaches
//! every process of the group, so the test processes need nothing from the adapter.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);
static FOLDER_TO_REMOVE: Mutex<Option<PathBuf>> = Mutex::new(None);

unsafe extern "C" {
    fn signal(number: i32, handler: extern "C" fn(i32)) -> usize;
}

extern "C" fn request_stop(_: i32) {
    // A signal handler must not touch process or file state; the waiting loops do that.
    STOP_REQUESTED.store(true, Ordering::Relaxed);
}

pub fn install_stop_handlers() {
    for number in [2, 15] {
        unsafe { signal(number, request_stop) };
    }
}

/// Names the folder that must not outlive a stopped adapter.
pub fn remove_on_stop(folder: Option<PathBuf>) {
    *FOLDER_TO_REMOVE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = folder;
}

pub fn exit_if_stopped() {
    if STOP_REQUESTED.load(Ordering::Relaxed) {
        if let Some(folder) = FOLDER_TO_REMOVE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
        {
            let _ = std::fs::remove_dir_all(folder);
        }
        std::process::exit(1);
    }
}
