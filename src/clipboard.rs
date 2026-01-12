use arboard::Clipboard;
use rand::{distributions::Alphanumeric, Rng};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use zeroize::Zeroize;

/// Clipboard manager — best-effort secure clearing:
/// - Sets clipboard immediately.
/// - Spawns a thread that, after `timeout_secs`, checks if clipboard still contains the same text.
///   If so, it overwrites the clipboard with random data several times and then clears it.
/// - Uses a fresh Clipboard instance in the spawned thread for cross-thread reliability.
pub struct ClipboardManager {
    clipboard: Arc<Mutex<Clipboard>>,
}

impl ClipboardManager {
    pub fn new() -> Result<Self, arboard::Error> {
        Ok(Self {
            clipboard: Arc::new(Mutex::new(Clipboard::new()?)),
        })
    }

    pub fn set_text(&self, mut text: String, timeout_secs: u64) {
        // Immediately set clipboard using the shared clipboard instance
        {
            let cb = Arc::clone(&self.clipboard);
            let mut clipboard = cb.lock().unwrap();
            if let Err(e) = clipboard.set_text(text.clone()) {
                eprintln!("Clipboard error: {}", e);
                return;
            }
        }

        if timeout_secs == 0 {
            // If no timeout requested, attempt to zeroize our local copy and return.
            text.zeroize();
            return;
        }

        // Keep an owned copy for verification in the spawned thread. We'll zeroize the app-visible copy later.
        let original = text.clone();

        // Zeroize the local copy ASAP (best-effort to remove from this process memory)
        text.zeroize();

        // Spawn a thread that will attempt to securely overwrite and clear the clipboard content.
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(timeout_secs));

            // Try to open a fresh Clipboard in this thread to perform reads/writes reliably.
            match Clipboard::new() {
                Ok(mut cb) => {
                    // If we can read the current clipboard and it matches the original secret,
                    // attempt multiple overwrites with random gibberish, then clear.
                    match cb.get_text() {
                        Ok(current) => {
                            if current == original {
                                // Overwrite multiple times with random data of same length
                                let len = original.chars().count().max(8);
                                for _ in 0..3 {
                                    let garbage: String = rand::thread_rng()
                                        .sample_iter(&Alphanumeric)
                                        .take(len)
                                        .map(char::from)
                                        .collect();
                                    if let Err(e) = cb.set_text(garbage.clone()) {
                                        eprintln!("Clipboard overwrite error: {}", e);
                                    }
                                    // small pause between overwrites to give other processes time to react
                                    thread::sleep(Duration::from_millis(80));
                                }
                                // Finally set to empty string
                                if let Err(e) = cb.set_text(String::new()) {
                                    eprintln!("Clipboard final clear error: {}", e);
                                }
                            } else {
                                // Clipboard changed; don't clobber what the user/other process set after us.
                            }
                        }
                        Err(e) => {
                            eprintln!("Clipboard read error in clearing thread: {}", e);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Clipboard thread open error: {}", e);
                }
            }

            // Zeroize the copy used by the thread as well.
            // Note: original is owned here; zeroize its heap contents now.
            // SAFETY: String::zeroize is provided by zeroize crate for owned strings.
            let mut owned = original;
            owned.zeroize();
        });
    }
}
