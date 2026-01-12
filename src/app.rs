use crate::db::DbHandler;
use crate::clipboard::ClipboardManager;
use crate::config::Config;
use anyhow::Result;
use keepass::db::{Entry, Group, Value};
use std::time::{Duration, Instant};

pub struct Toast {
    pub message: String,
    pub expires_at: Instant,
    pub color: ratatui::style::Color,
}

#[derive(PartialEq)]
pub enum AppState {
    Login,
    Main,
    Settings,
    PasswordGenerator,
    NewEntry,
}

pub struct App {
    pub db_handler: Option<DbHandler>,
    pub state: AppState,
    pub clipboard_manager: ClipboardManager,
    pub config: Config,
    
    // Login form fields
    pub db_path: String,
    pub password: String,
    pub keyfile_path: String,
    pub login_error: Option<String>,
    pub active_field: usize, // 0: password, 1: db_path, 2: keyfile

    // Main view state
    pub selected_entry_index: usize,
    pub entries: Vec<Entry>,
    pub search_query: String,
    pub is_searching: bool,

    // New Entry fields
    pub new_entry_title: String,
    pub new_entry_username: String,
    pub new_entry_password: String,
    pub new_entry_url: String,
    pub new_entry_field_index: usize,

    // Settings / generator
    pub generated_password: String,

    // Toasts
    pub toasts: Vec<Toast>,

    // TOTP display
    pub totp_code: Option<String>,
    pub totp_life: Option<u64>,

    // Reveal password toggle
    pub reveal_password: bool,
}

impl App {
    pub fn new() -> Result<Self> {
        let config = Config::load();
        
        Ok(Self {
            db_handler: None,
            state: AppState::Login,
            clipboard_manager: ClipboardManager::new().map_err(|e| anyhow::anyhow!(e))?,
            db_path: if config.remember_paths { config.db_path.clone() } else { String::new() },
            password: String::new(),
            keyfile_path: if config.remember_paths { config.keyfile_path.clone() } else { String::new() },
            login_error: None,
            active_field: 0,
            selected_entry_index: 0,
            entries: Vec::new(),
            search_query: String::new(),
            is_searching: false,
            new_entry_title: String::new(),
            new_entry_username: String::new(),
            new_entry_password: String::new(),
            new_entry_url: String::new(),
            new_entry_field_index: 0,
            generated_password: String::new(),
            config,
            toasts: Vec::new(),
            totp_code: None,
            totp_life: None,
            reveal_password: false,
        })
    }

    pub fn show_toast(&mut self, message: String, color: ratatui::style::Color) {
        self.toasts.push(Toast {
            message,
            expires_at: Instant::now() + Duration::from_secs(3),
            color,
        });
    }

    pub fn update_toasts(&mut self) {
        let now = Instant::now();
        self.toasts.retain(|t| t.expires_at > now);
    }

    pub fn try_login(&mut self) {
        let password = if self.password.is_empty() { None } else { Some(self.password.clone()) };
        let keyfile = if self.keyfile_path.is_empty() { None } else { Some(self.keyfile_path.clone()) };

        match DbHandler::open(&self.db_path, password, keyfile.as_ref()) {
            Ok(handler) => {
                self.db_handler = Some(handler);
                self.refresh_entries();
                self.state = AppState::Main;
                self.login_error = None;
                self.password.clear();
                
                // Save config on successful login if enabled
                if self.config.remember_paths {
                    self.config.db_path = self.db_path.clone();
                    self.config.keyfile_path = self.keyfile_path.clone();
                    self.config.save();
                }
                self.show_toast("Database unlocked successfully".to_string(), ratatui::style::Color::Green);
            }
            Err(e) => {
                self.login_error = Some(format!("Error: {}", e));
            }
        }
    }

    pub fn refresh_entries(&mut self) {
        if let Some(handler) = &self.db_handler {
            let mut entries = Vec::new();
            Self::collect_entries(&handler.db.root, &mut entries);
            
            if !self.search_query.is_empty() {
                let query = self.search_query.to_lowercase();
                entries.retain(|e| {
                    e.get_title().unwrap_or("").to_lowercase().contains(&query) ||
                    e.get_username().unwrap_or("").to_lowercase().contains(&query) ||
                    e.get_url().unwrap_or("").to_lowercase().contains(&query)
                });
            }

            self.entries = entries;
            if self.selected_entry_index >= self.entries.len() && !self.entries.is_empty() {
                self.selected_entry_index = self.entries.len() - 1;
            }
            self.update_totp();
        }
    }

    fn collect_entries(group: &Group, entries: &mut Vec<Entry>) {
        for entry in group.entries() {
            entries.push(entry.clone());
        }
        for child in group.groups() {
            Self::collect_entries(child, entries);
        }
    }

    pub fn copy_username(&mut self) {
        if let Some(entry) = self.get_selected_entry() {
            let title = entry.get_title().unwrap_or("Unknown Entry");
            if let Some(val) = entry.get_username() {
                self.clipboard_manager.set_text(val.to_string(), self.config.clipboard_timeout);
                self.show_toast(format!("Username from '{}' copied", title), ratatui::style::Color::Green);
            } else {
                self.show_toast("No username to copy".to_string(), ratatui::style::Color::Red);
            }
        }
    }

    pub fn copy_password(&mut self) {
        if let Some(entry) = self.get_selected_entry() {
            let title = entry.get_title().unwrap_or("Unknown Entry");
            if let Some(val) = entry.get_password() {
                self.clipboard_manager.set_text(val.to_string(), self.config.clipboard_timeout);
                self.show_toast(format!("Password from '{}' copied", title), ratatui::style::Color::Green);
            } else {
                self.show_toast("No password to copy".to_string(), ratatui::style::Color::Red);
            }
        }
    }

    pub fn copy_url(&mut self) {
        if let Some(entry) = self.get_selected_entry() {
            let title = entry.get_title().unwrap_or("Unknown Entry");
            if let Some(val) = entry.get_url() {
                self.clipboard_manager.set_text(val.to_string(), self.config.clipboard_timeout);
                self.show_toast(format!("URL from '{}' copied", title), ratatui::style::Color::Green);
            } else {
                self.show_toast("No URL to copy".to_string(), ratatui::style::Color::Red);
            }
        }
    }

    pub fn copy_totp(&mut self) {
        if let Some(entry) = self.get_selected_entry() {
            let title = entry.get_title().unwrap_or("Unknown Entry");
            match entry.get_otp() {
                Ok(otp) => match otp.value_now() {
                    Ok(otp_code) => {
                        self.clipboard_manager
                            .set_text(otp_code.code, self.config.clipboard_timeout);
                        self.show_toast(
                            format!("TOTP from '{}' copied", title),
                            ratatui::style::Color::Green,
                        );
                    }
                    Err(_) => {
                        self.show_toast(
                            "Could not generate TOTP: System time error".to_string(),
                            ratatui::style::Color::Red,
                        );
                    }
                },
                Err(_) => {
                    self.show_toast(
                        "No valid TOTP information found in entry".to_string(),
                        ratatui::style::Color::Red,
                    );
                }
            }
        }
    }

    pub fn get_selected_entry(&self) -> Option<&Entry> {
        self.entries.get(self.selected_entry_index)
    }

    pub fn tick(&mut self) {
        // This is called once per second
        self.update_toasts();
        self.update_totp();
    }

    pub fn update_totp(&mut self) {
        if let Some(entry) = self.get_selected_entry() {
            if let Ok(otp) = entry.get_otp() {
                if let Ok(otp_code) = otp.value_now() {
                    self.totp_code = Some(otp_code.code);
                    self.totp_life = Some(otp_code.valid_for.as_secs());
                    return;
                }
            }
        }
        // If no entry is selected or it has no TOTP, clear the fields
        self.totp_code = None;
        self.totp_life = None;
    }

    pub fn next_entry(&mut self) {
        if !self.entries.is_empty() {
            self.selected_entry_index = (self.selected_entry_index + 1) % self.entries.len();
            self.update_totp();
        }
    }

    pub fn prev_entry(&mut self) {
        if !self.entries.is_empty() {
            if self.selected_entry_index == 0 {
                self.selected_entry_index = self.entries.len() - 1;
            } else {
                self.selected_entry_index -= 1;
            }
            self.update_totp();
        }
    }

    pub fn delete_selected_entry(&mut self) -> Result<()> {
        if let Some(entry) = self.get_selected_entry().cloned() {
            let title = entry.get_title().unwrap_or("Unknown Entry").to_string();
            if let Some(handler) = &mut self.db_handler {
                Self::remove_entry_from_group(&mut handler.db.root, &entry);
                handler.save()?;
                self.refresh_entries();
                self.show_toast(format!("Entry '{}' deleted", title), ratatui::style::Color::Green);
            }
        }
        Ok(())
    }

    fn remove_entry_from_group(group: &mut Group, entry_to_remove: &Entry) {
        let entry_uuid = entry_to_remove.uuid;
        group.entries_mut().retain(|e| e.uuid != entry_uuid);
        for child in group.groups_mut() {
            Self::remove_entry_from_group(child, entry_to_remove);
        }
    }

    pub fn add_new_entry(&mut self) -> Result<()> {
        if let Some(handler) = &mut self.db_handler {
            let mut entry = Entry::new();
            entry.fields.insert("Title".to_string(), Value::Unprotected(self.new_entry_title.clone()));
            entry.fields.insert("UserName".to_string(), Value::Unprotected(self.new_entry_username.clone()));
            entry.fields.insert("Password".to_string(), Value::Unprotected(self.new_entry_password.clone()));
            entry.fields.insert("URL".to_string(), Value::Unprotected(self.new_entry_url.clone()));
            
            handler.db.root.add_child(entry);
            handler.save()?;
            
            let title = self.new_entry_title.clone();
            self.new_entry_title.clear();
            self.new_entry_username.clear();
            self.new_entry_password.clear();
            self.new_entry_url.clear();
            
            self.refresh_entries();
            self.state = AppState::Main;
            self.show_toast(format!("Entry '{}' created", title), ratatui::style::Color::Green);
        }
        Ok(())
    }
}
