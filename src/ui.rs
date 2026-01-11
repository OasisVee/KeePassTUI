use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, ListState},
    Frame,
};
use crate::app::{App, AppState};

pub fn render(f: &mut Frame, app: &mut App) {
    match app.state {
        AppState::Login => render_login(f, app),
        AppState::Main => render_main(f, app),
        AppState::Settings => render_settings(f, app),
        AppState::PasswordGenerator => render_password_generator(f, app),
        AppState::NewEntry => render_new_entry(f, app),
    }
    render_toasts(f, app);
}

fn render_toasts(f: &mut Frame, app: &App) {
    let mut offset = 0;
    for toast in &app.toasts {
        let width = toast.message.len() as u16 + 4;
        let height = 3;
        let area = Rect::new(f.area().width - width - 1, offset + 1, width, height);
        
        // Ensure we don't draw outside bounds
        if area.bottom() > f.area().height {
            break;
        }

        let block = Block::default()
            .borders(Borders::ALL)
            .style(Style::default().fg(toast.color));
        let p = Paragraph::new(toast.message.as_str())
            .block(block)
            .style(Style::default().fg(toast.color));
        
        f.render_widget(Clear, area);
        f.render_widget(p, area);
        
        offset += height;
    }
}

fn render_login(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 40, f.area());
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3), // Password
            Constraint::Length(3), // DB Path
            Constraint::Length(3), // Keyfile
            Constraint::Length(3), // Help
            Constraint::Min(0),    // Error
        ])
        .split(area);

    let block = Block::default().title(" KeePassTUI Login ").borders(Borders::ALL);
    f.render_widget(block, area);

    // Password Input
    let pw_style = if app.active_field == 0 { Style::default().fg(Color::Yellow) } else { Style::default() };
    let masked_password: String = "*".repeat(app.password.len());
    let pw_input = Paragraph::new(masked_password)
        .style(pw_style)
        .block(Block::default().title(" Password ").borders(Borders::ALL));
    f.render_widget(pw_input, chunks[0]);

    // Database Path Input
    let db_style = if app.active_field == 1 { Style::default().fg(Color::Yellow) } else { Style::default() };
    let db_input = Paragraph::new(app.db_path.as_str())
        .style(db_style)
        .block(Block::default().title(" Database Path ").borders(Borders::ALL));
    f.render_widget(db_input, chunks[1]);

    // Keyfile Path Input
    let kf_style = if app.active_field == 2 { Style::default().fg(Color::Yellow) } else { Style::default() };
    let kf_input = Paragraph::new(app.keyfile_path.as_str())
        .style(kf_style)
        .block(Block::default().title(" Keyfile Path (Optional) ").borders(Borders::ALL));
    f.render_widget(kf_input, chunks[2]);

    let help_text = Paragraph::new("Tab: Switch Fields | Enter: Login | Esc: Quit");
    f.render_widget(help_text, chunks[3]);

    if let Some(ref err) = app.login_error {
        let err_text = Paragraph::new(err.as_str())
            .style(Style::default().fg(Color::Red))
            .block(Block::default().title(" Error ").borders(Borders::ALL));
        f.render_widget(err_text, chunks[4]);
    }
}

fn render_main(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Search / Header
            Constraint::Min(0),    // List
            Constraint::Length(3), // Footer
        ])
        .split(f.area());

    let header_title = if app.is_searching {
        format!(" Searching: {} ", app.search_query)
    } else {
        " KeePassTUI ".to_string()
    };
    
    let header = Paragraph::new(header_title)
        .block(Block::default().borders(Borders::ALL).title(" Status "));
    f.render_widget(header, chunks[0]);

    let items: Vec<ListItem> = app.entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let title = e.get_title().unwrap_or("[No Title]");
            let username = e.get_username().unwrap_or("");
            let mut line = format!("{:<30} | {}", title, username);

            // If the item is selected and has a TOTP, append it
            if i == app.selected_entry_index {
                if let (Some(code), Some(life)) = (&app.totp_code, app.totp_life) {
                    line.push_str(&format!("  |  TOTP: {} ({}s)", code, life));
                }
            }
            ListItem::new(line)
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.selected_entry_index));

    let list = List::new(items)
        .block(Block::default().title(" Entries ").borders(Borders::ALL))
        .highlight_style(Style::default().bg(Color::Blue).add_modifier(Modifier::BOLD))
        .highlight_symbol(">>> ");
    
    f.render_stateful_widget(list, chunks[1], &mut state);

    let footer = Paragraph::new("u: User | p: Pass | t: TOTP | l: URL | /: Search | n: New | d: Del | s: Settings | g: Gen | q: Quit")
        .block(Block::default().borders(Borders::ALL).title(" Commands "));
    f.render_widget(footer, chunks[2]);
}

fn render_new_entry(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 60, f.area());
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);

    let block = Block::default().title(" New Entry ").borders(Borders::ALL);
    f.render_widget(Clear, area);
    f.render_widget(block, area);

    let title_style = if app.new_entry_field_index == 0 { Style::default().fg(Color::Yellow) } else { Style::default() };
    f.render_widget(Paragraph::new(app.new_entry_title.as_str()).style(title_style).block(Block::default().title(" Title ").borders(Borders::ALL)), chunks[0]);

    let user_style = if app.new_entry_field_index == 1 { Style::default().fg(Color::Yellow) } else { Style::default() };
    f.render_widget(Paragraph::new(app.new_entry_username.as_str()).style(user_style).block(Block::default().title(" Username ").borders(Borders::ALL)), chunks[1]);

    let pass_style = if app.new_entry_field_index == 2 { Style::default().fg(Color::Yellow) } else { Style::default() };
    f.render_widget(Paragraph::new(app.new_entry_password.as_str()).style(pass_style).block(Block::default().title(" Password ").borders(Borders::ALL)), chunks[2]);

    let url_style = if app.new_entry_field_index == 3 { Style::default().fg(Color::Yellow) } else { Style::default() };
    f.render_widget(Paragraph::new(app.new_entry_url.as_str()).style(url_style).block(Block::default().title(" URL ").borders(Borders::ALL)), chunks[3]);

    f.render_widget(Paragraph::new("Tab: Switch | Enter: Save | Esc: Cancel"), chunks[4]);
}

fn render_settings(f: &mut Frame, app: &App) {
    let area = centered_rect(50, 30, f.area());
    let block = Block::default().title(" Settings ").borders(Borders::ALL);
    let text = format!(
        "Clipboard Timeout: {}s (+/-)\nRemember Paths: {} (r)\n\n(Press Esc to save & return)", 
        app.config.clipboard_timeout,
        if app.config.remember_paths { "Yes" } else { "No" }
    );
    let p = Paragraph::new(text).block(block);
    f.render_widget(Clear, area);
    f.render_widget(p, area);
}

fn render_password_generator(f: &mut Frame, app: &App) {
    let area = centered_rect(50, 30, f.area());
    let block = Block::default().title(" Password Generator ").borders(Borders::ALL);
    let text = format!("Password: {}\n\n(Press Enter to generate, c to copy, Esc to return)", app.generated_password);
    let p = Paragraph::new(text).block(block);
    f.render_widget(Clear, area);
    f.render_widget(p, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
