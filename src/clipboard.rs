use arboard::Clipboard;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub struct ClipboardManager {
    clipboard: Arc<Mutex<Clipboard>>,
}

impl ClipboardManager {
    pub fn new() -> Result<Self, arboard::Error> {
        Ok(Self {
            clipboard: Arc::new(Mutex::new(Clipboard::new()?)),
        })
    }

    pub fn set_text(&self, text: String, timeout_secs: u64) {
        let cb = Arc::clone(&self.clipboard);
        let mut clipboard = cb.lock().unwrap();
        if let Err(e) = clipboard.set_text(text.clone()) {
            eprintln!("Clipboard error: {}", e);
            return;
        }
        drop(clipboard);

        if timeout_secs > 0 {
            thread::spawn(move || {
                thread::sleep(Duration::from_secs(timeout_secs));
                let mut clipboard = cb.lock().unwrap();
                // Only clear if it's still the same text (primitive check)
                if let Ok(current) = clipboard.get_text() {
                    if current == text {
                        let _ = clipboard.set_text("".to_string());
                    }
                }
            });
        }
    }
}
