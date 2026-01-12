mod app;
mod db;
mod ui;
mod clipboard;
mod config;

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{io, time::{Duration, Instant}};
use rand::Rng;

use crate::app::{App, AppState};

fn main() -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run it
    let mut app = App::new()?;
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err);
    }

    Ok(())
}

fn generate_password(len: usize) -> String {
    rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(len)
        .map(char::from)
        .collect()
}

fn run_app<B: ratatui::backend::Backend>(terminal: &mut Terminal<B>, app: &mut App) -> Result<()> 
where
    <B as ratatui::backend::Backend>::Error: Send + Sync + 'static,
{
    let tick_rate = Duration::from_millis(250);
    let mut last_tick = Instant::now();
    app.update_totp(); // Initial TOTP load

    loop {
        terminal.draw(|f| ui::render(f, app))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if crossterm::event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match app.state {
                    AppState::Login => {
                        match key.code {
                            KeyCode::Char('c') if key.modifiers.contains(event::KeyModifiers::CONTROL) => return Ok(()),
                            KeyCode::Esc => return Ok(()),
                            KeyCode::Tab => {
                                app.active_field = (app.active_field + 1) % 3;
                            }
                            KeyCode::Enter => {
                                app.try_login();
                            }
                            KeyCode::Backspace => {
                                match app.active_field {
                                    0 => { app.password.pop(); }
                                    1 => { app.db_path.pop(); }
                                    2 => { app.keyfile_path.pop(); }
                                    _ => {}
                                }
                            }
                            KeyCode::Char(c) => {
                                match app.active_field {
                                    0 => { app.password.push(c); }
                                    1 => { app.db_path.push(c); }
                                    2 => { app.keyfile_path.push(c); }
                                    _ => {}
                                }
                            }
                            _ => {}
                        }
                    }
                    AppState::Main => {
                        if app.is_searching {
                            match key.code {
                                KeyCode::Enter | KeyCode::Esc => {
                                    app.is_searching = false;
                                }
                                KeyCode::Backspace => {
                                    app.search_query.pop();
                                    app.refresh_entries();
                                }
                                KeyCode::Char(c) => {
                                    app.search_query.push(c);
                                    app.refresh_entries();
                                }
                                _ => {}
                            }
                        } else {
                            match key.code {
                                KeyCode::Char('q') => return Ok(()),
                                KeyCode::Char('/') => {
                                    app.is_searching = true;
                                    app.search_query.clear();
                                    app.refresh_entries();
                                }
                                KeyCode::Down | KeyCode::Char('j') => app.next_entry(),
                                KeyCode::Up | KeyCode::Char('k') => app.prev_entry(),
                                KeyCode::Char('u') => app.copy_username(),
                                KeyCode::Char('p') => app.copy_password(),
                                KeyCode::Char('t') => app.copy_totp(),
                                KeyCode::Char('l') => app.copy_url(),
                                KeyCode::Char('s') => app.state = AppState::Settings,
                                KeyCode::Char('g') => app.state = AppState::PasswordGenerator,
                                KeyCode::Char('n') => app.state = AppState::NewEntry,
                                KeyCode::Char('d') => {
                                    app.delete_selected_entry()?;
                                }
                                KeyCode::Char('v') => {
                                    // Reveal toggle
                                    app.reveal_password = !app.reveal_password;
                                    let msg = if app.reveal_password {
                                        "Password reveal: ON"
                                    } else {
                                        "Password reveal: OFF"
                                    };
                                    app.show_toast(msg.to_string(), ratatui::style::Color::Yellow);
                                }
                                KeyCode::Esc => {
                                    if !app.search_query.is_empty() {
                                        app.search_query.clear();
                                        app.refresh_entries();
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    AppState::NewEntry => {
                        match key.code {
                            KeyCode::Esc => app.state = AppState::Main,
                            KeyCode::Tab => {
                                app.new_entry_field_index = (app.new_entry_field_index + 1) % 4;
                            }
                            KeyCode::Enter => {
                                app.add_new_entry()?;
                            }
                            KeyCode::Backspace => {
                                match app.new_entry_field_index {
                                    0 => { app.new_entry_title.pop(); }
                                    1 => { app.new_entry_username.pop(); }
                                    2 => { app.new_entry_password.pop(); }
                                    3 => { app.new_entry_url.pop(); }
                                    _ => {}
                                }
                            }
                            KeyCode::Char(c) => {
                                match app.new_entry_field_index {
                                    0 => { app.new_entry_title.push(c); }
                                    1 => { app.new_entry_username.push(c); }
                                    2 => { app.new_entry_password.push(c); }
                                    3 => { app.new_entry_url.push(c); }
                                    _ => {}
                                }
                            }
                            _ => {}
                        }
                    }
                    AppState::Settings => {
                        match key.code {
                            KeyCode::Esc => {
                                app.state = AppState::Main;
                                app.config.save(); // Save config on exit settings
                            }
                            KeyCode::Char('+') | KeyCode::Char('=') => app.config.clipboard_timeout += 5,
                            KeyCode::Char('-') => {
                                if app.config.clipboard_timeout >= 5 {
                                    app.config.clipboard_timeout -= 5;
                                }
                            }
                            KeyCode::Char('r') => {
                                app.config.remember_paths = !app.config.remember_paths;
                            }
                            _ => {}
                        }
                    }
                    AppState::PasswordGenerator => {
                        match key.code {
                            KeyCode::Esc => app.state = AppState::Main,
                            KeyCode::Enter => {
                                app.generated_password = generate_password(20);
                            }
                            KeyCode::Char('c') => {
                                if !app.generated_password.is_empty() {
                                    app.clipboard_manager.set_text(app.generated_password.clone(), app.config.clipboard_timeout);
                                    app.show_toast("Generated password copied".to_string(), ratatui::style::Color::Green);
                                    app.state = AppState::Main;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.tick();
            last_tick = Instant::now();
        }
    }
}
