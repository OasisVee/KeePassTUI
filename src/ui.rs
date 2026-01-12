use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Gauge, List, ListItem, ListState, Paragraph, BorderType},
    Frame,
};
use crate::app::{App, AppState};

fn truncate_middle(s: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    if s.len() <= max {
        s.to_string()
    } else if max <= 3 {
        "...".to_string()
    } else {
        let keep = max - 3;
        let head = keep / 2;
        let tail = keep - head;
        format!("{}...{}", &s[0..head], &s[s.len() - tail..s.len()])
    }
}

/// Lightweight subsequence fuzzy highlight: match pattern characters (in order) against text.
/// Returns owned Spans so we can build Lines safely.
fn highlight_fuzzy_spans(
    text: &str,
    pattern: &str,
    normal_style: Style,
    match_style: Style,
) -> Vec<Span<'static>> {
    if pattern.is_empty() {
        return vec![Span::styled(text.to_string(), normal_style)];
    }

    let pattern_chars: Vec<char> = pattern
        .chars()
        .flat_map(|c| c.to_lowercase())
        .collect();

    let mut pi = 0usize;
    let mut spans: Vec<Span<'static>> = Vec::new();

    for ch in text.chars() {
        let lower_ch = ch.to_lowercase().next().unwrap_or(ch);
        if pi < pattern_chars.len() && lower_ch == pattern_chars[pi] {
            spans.push(Span::styled(ch.to_string(), match_style));
            pi += 1;
        } else {
            spans.push(Span::styled(ch.to_string(), normal_style));
        }
    }

    spans
}

pub fn render(f: &mut Frame, app: &mut App) {
    match app.state {
        AppState::Login => render_login(f, app),
        AppState::Main => render_main(f, app),
        AppState::Settings => render_settings(f, app),
        AppState::PasswordGenerator => render_password_generator(f, app),
        AppState::NewEntry => render_new_entry(f, app),
    }
    // Draw toasts last so they overlay other widgets.
    render_toasts(f, app);
}

fn render_toasts(f: &mut Frame, app: &App) {
    // Opaque stacked toasts, positioned above footer at bottom-right.
    let area = f.area();
    let footer_height: u16 = 3;
    let margin_y: u16 = 1;
    let max_stack_height = area.height.saturating_sub(footer_height + margin_y);

    let max_width = (area.width / 3).max(30);
    let mut offset_from_top = max_stack_height;

    for toast in app.toasts.iter().rev() {
        let height = 3u16;
        if offset_from_top < height {
            break;
        }
        let rect = Rect {
            x: area.width.saturating_sub(max_width) - 1,
            y: offset_from_top.saturating_sub(height),
            width: max_width,
            height,
        };

        // Clear underlying area then draw opaque block + text
        f.render_widget(Clear, rect);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .style(Style::default().bg(toast.color).fg(Color::Black));
        f.render_widget(block, rect);

        if rect.width >= 4 && rect.height >= 3 {
            let inner = Rect {
                x: rect.x + 1,
                y: rect.y + 1,
                width: rect.width.saturating_sub(2),
                height: rect.height.saturating_sub(2),
            };
            let msg = truncate_middle(&toast.message, inner.width as usize);
            let text_span = Span::styled(msg, Style::default().fg(Color::Black).bg(toast.color).add_modifier(Modifier::BOLD));
            let line = Line::from(vec![text_span]);
            let para = Paragraph::new(vec![line]).style(Style::default().bg(toast.color));
            let text_area = Rect { x: inner.x, y: inner.y, width: inner.width, height: 1 };
            f.render_widget(para, text_area);
        }

        offset_from_top = rect.y.saturating_sub(1);
    }
}

fn render_login(f: &mut Frame, app: &App) {
    // Keep field order consistent with main.rs key handling:
    // active_field: 0=password, 1=db_path, 2=keyfile_path
    let area = centered_rect(50, 40, f.area());
    let outer = Block::default()
        .title(" KeePassTUI — Login ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded);
    f.render_widget(outer, area);

    // Layout: Password, DB Path, Keyfile
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3), // Password (active_field == 0)
            Constraint::Length(3), // DB Path (active_field == 1)
            Constraint::Length(3), // Keyfile (active_field == 2)
            Constraint::Length(1), // Spacer
            Constraint::Length(2), // Hints / Error
        ])
        .split(area);

    // Password Input (masked)
    let pw_style = if app.active_field == 0 {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };
    let masked_password: String = "*".repeat(app.password.len());
    let pw_input = Paragraph::new(masked_password)
        .style(pw_style)
        .block(Block::default().title(" Password ").borders(Borders::ALL).border_type(BorderType::Rounded));
    f.render_widget(pw_input, chunks[0]);

    // DB Path Input
    let db_style = if app.active_field == 1 {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };
    let db_text = if app.db_path.is_empty() {
        "<db path>".to_string()
    } else {
        truncate_middle(&app.db_path, (chunks[1].width as usize) - 4)
    };
    let db_input = Paragraph::new(db_text)
        .style(db_style)
        .block(Block::default().title(" Database Path ").borders(Borders::ALL).border_type(BorderType::Rounded));
    f.render_widget(db_input, chunks[1]);

    // Keyfile Input
    let kf_style = if app.active_field == 2 {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };
    let kf_text = if app.keyfile_path.is_empty() {
        "<optional keyfile>".to_string()
    } else {
        truncate_middle(&app.keyfile_path, (chunks[2].width as usize) - 4)
    };
    let kf_input = Paragraph::new(kf_text)
        .style(kf_style)
        .block(Block::default().title(" Keyfile Path (Optional) ").borders(Borders::ALL).border_type(BorderType::Rounded));
    f.render_widget(kf_input, chunks[2]);

    // Hints
    let hint_text = "Tab: Switch Fields | Enter: Login | Esc: Quit";
    let hint = Paragraph::new(hint_text).style(Style::default().fg(Color::Gray));
    f.render_widget(hint, chunks[4]);

    // Error (if any)
    if let Some(ref err) = app.login_error {
        let err_text = Paragraph::new(err.as_str()).style(Style::default().fg(Color::Red))
            .block(Block::default().title(" Error ").borders(Borders::ALL).border_type(BorderType::Rounded));
        let err_area = Rect { x: area.x + 2, y: area.y + area.height.saturating_sub(6), width: area.width.saturating_sub(4), height: 3 };
        f.render_widget(err_text, err_area);
    }
}

fn render_main(f: &mut Frame, app: &mut App) {
    // Overall layout: header, row with left/right panes, footer
    let outer_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(6), Constraint::Length(3)])
        .split(f.area());

    // Header
    let db_short = if app.db_path.is_empty() { "[no db]".to_string() } else { truncate_middle(&app.db_path, 60) };
    let header = Block::default()
        .title(format!(" KeePassTUI  •  DB: {} ", db_short))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(header, outer_chunks[0]);

    // Body split: left list (30%) and right details (70%)
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(outer_chunks[1]);

    // Left pane: Titles list
    let left = body[0];
    let right = body[1];

    let mut list_items: Vec<ListItem> = Vec::new();
    let normal_style = Style::default().fg(Color::White);
    let match_style = Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD);

    for e in app.entries.iter() {
        let title = e.get_title().unwrap_or("[No Title]");
        let spans = highlight_fuzzy_spans(title, &app.search_query, normal_style, match_style);
        let line = Line::from(spans);
        list_items.push(ListItem::new(vec![line]));
    }

    let mut list_state = ListState::default();
    if app.entries.is_empty() {
        list_state.select(None);
    } else {
        list_state.select(Some(app.selected_entry_index.min(app.entries.len() - 1)));
    }

    let list_block = Block::default().title("Entries").borders(Borders::ALL).border_type(BorderType::Rounded);
    let list_widget = List::new(list_items)
        .block(list_block)
        .highlight_style(Style::default().bg(Color::Blue).fg(Color::White).add_modifier(Modifier::BOLD))
        .highlight_symbol(">> ");
    f.render_stateful_widget(list_widget, left, &mut list_state);

    // Right pane: modular stacked boxes showing improved details
    let right_outer = Block::default().title(" Details ").borders(Borders::ALL).border_type(BorderType::Rounded);
    f.render_widget(right_outer, right);

    let inner = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // big title
            Constraint::Length(3), // username
            Constraint::Length(3), // password
            Constraint::Length(3), // url
            Constraint::Length(5), // totp block (code + gauge)
            Constraint::Min(0),    // extra/notes
        ])
        .split(right);

    if let Some(entry) = app.entries.get(app.selected_entry_index) {
        // Title: bold cyan
        let title = entry.get_title().unwrap_or("[No Title]");
        let title_span = Span::styled(title.to_string(), Style::default().add_modifier(Modifier::BOLD).fg(Color::Cyan));
        let title_line = Line::from(vec![title_span]);
        f.render_widget(Paragraph::new(vec![title_line]).block(Block::default().borders(Borders::NONE)), inner[0]);

        // username row
        let username = entry.get_username().unwrap_or("");
        let uname_line = Line::from(vec![
            Span::styled(format!("{:>10}", "Username:"), Style::default().fg(Color::Gray)),
            Span::raw(" "),
            Span::styled(truncate_middle(username, (inner[1].width as usize).saturating_sub(14)), Style::default().fg(Color::White)),
        ]);
        f.render_widget(Paragraph::new(vec![uname_line]).block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded)), inner[1]);

        // password row (reveal toggle)
        let pass_display = if app.reveal_password {
            entry.get_password().unwrap_or("").to_string()
        } else {
            "****".to_string()
        };
        let pass_line = Line::from(vec![
            Span::styled(format!("{:>10}", "Password:"), Style::default().fg(Color::Gray)),
            Span::raw(" "),
            Span::styled(pass_display.clone(), if app.reveal_password { Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD) } else { Style::default().fg(Color::Magenta) }),
            Span::raw(" "),
            Span::styled("(press 'p' to copy, 'v' to toggle reveal)", Style::default().fg(Color::Gray)),
        ]);
        f.render_widget(Paragraph::new(vec![pass_line]).block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded)), inner[2]);

        // url row
        let url = entry.get_url().unwrap_or("");
        let url_display = truncate_middle(url, (inner[3].width as usize).saturating_sub(14));
        let url_line = Line::from(vec![
            Span::styled(format!("{:>10}", "URL:"), Style::default().fg(Color::Gray)),
            Span::raw(" "),
            Span::styled(url_display, Style::default().fg(Color::White)),
        ]);
        f.render_widget(Paragraph::new(vec![url_line]).block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded)), inner[3]);

        // TOTP area
        let totp_block = Block::default().title("TOTP").borders(Borders::ALL).border_type(BorderType::Rounded);
        f.render_widget(totp_block, inner[4]);

        if let Some(code) = &app.totp_code {
            // code centered near top
            let code_para = Paragraph::new(Span::styled(code.to_string(), Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)));
            let code_area = Rect { x: inner[4].x + 1, y: inner[4].y + 1, width: inner[4].width.saturating_sub(2), height: 1 };
            f.render_widget(code_para, code_area);

            // gauge below
            if let Some(life) = app.totp_life {
                let gauge_area = Rect { x: inner[4].x + 2, y: inner[4].y + 2, width: inner[4].width.saturating_sub(4), height: 1 };
                let pct = ((life as f64) / 30.0).max(0.0).min(1.0);
                let g = Gauge::default().ratio(pct).gauge_style(Style::default().fg(Color::Magenta).bg(Color::Black)).block(Block::default().borders(Borders::NONE));
                f.render_widget(g, gauge_area);

                // time remaining under gauge
                let time_span = Span::styled(format!("{}s", life), Style::default().fg(Color::Magenta));
                let time_line = Line::from(vec![time_span]);
                let time_area = Rect { x: inner[4].x + 1, y: inner[4].y + 3, width: inner[4].width.saturating_sub(2), height: 1 };
                let time_para = Paragraph::new(vec![time_line]).block(Block::default().borders(Borders::NONE));
                f.render_widget(time_para, time_area);
            }
        } else {
            let na_para = Paragraph::new(Span::styled("n/a", Style::default().fg(Color::Gray)));
            f.render_widget(na_para.block(Block::default().borders(Borders::NONE)), inner[4]);
        }

        // Extra/notes
        let mut desc_lines: Vec<Line> = Vec::new();
        if let Some(notes) = entry.get("Notes") {
            let snippet = truncate_middle(notes, (inner[5].width as usize).saturating_sub(4));
            desc_lines.push(Line::from(Span::styled(snippet, Style::default().fg(Color::White))));
        } else {
            desc_lines.push(Line::from(Span::styled("No extra details", Style::default().fg(Color::Gray))));
        }
        f.render_widget(Paragraph::new(desc_lines).block(Block::default().title("Extra").borders(Borders::ALL).border_type(BorderType::Rounded)), inner[5]);
    } else {
        let placeholder = Paragraph::new("No entry selected").style(Style::default().fg(Color::Gray));
        f.render_widget(placeholder, inner[0]);
    }

    // Footer
    let footer_text = if app.is_searching {
        format!("Search: '{}'  •  Enter: finish search  •  Esc: cancel", app.search_query)
    } else {
        let mut parts = vec!["j/k: Navigate", "/: Search", "n: New", "d: Del", "s: Settings", "g: Gen", "q: Quit"];
        if !app.entries.is_empty() {
            parts.splice(1..1, vec!["u: User", "p: Pass", "t: TOTP", "l: URL"]);
        } else {
            parts.insert(0, "No entries");
        }
        parts.join(" • ")
    };

    let footer = Paragraph::new(footer_text).block(Block::default().borders(Borders::ALL).title("Commands").border_type(BorderType::Rounded)).style(Style::default().fg(Color::Gray));
    f.render_widget(footer, outer_chunks[2]);
}

fn render_new_entry(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 50, f.area());
    f.render_widget(Clear, area);

    let block = Block::default().title(" New Entry ").borders(Borders::ALL).border_type(BorderType::Rounded);
    f.render_widget(block, area);

    let chunks = Layout::default().direction(Direction::Vertical).margin(2).constraints([
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Min(0),
    ]).split(area);

    f.render_widget(Paragraph::new(app.new_entry_title.as_str()).block(Block::default().title("Title").borders(Borders::ALL).border_type(BorderType::Rounded)), chunks[0]);
    f.render_widget(Paragraph::new(app.new_entry_username.as_str()).block(Block::default().title("Username").borders(Borders::ALL).border_type(BorderType::Rounded)), chunks[1]);
    f.render_widget(Paragraph::new(app.new_entry_password.as_str()).block(Block::default().title("Password").borders(Borders::ALL).border_type(BorderType::Rounded)), chunks[2]);
    f.render_widget(Paragraph::new(app.new_entry_url.as_str()).block(Block::default().title("URL").borders(Borders::ALL).border_type(BorderType::Rounded)), chunks[3]);

    f.render_widget(Paragraph::new("Tab: Switch | Enter: Save | Esc: Cancel").style(Style::default().fg(Color::Gray)), chunks[4]);
}

fn render_settings(f: &mut Frame, app: &App) {
    let area = centered_rect(50, 40, f.area());
    f.render_widget(Clear, area);

    let block = Block::default().title(" Settings ").borders(Borders::ALL).border_type(BorderType::Rounded);
    f.render_widget(block, area);

    let text = format!("Clipboard Timeout: {}s  [+/-]\nRemember Paths: {}  [r]\n\n(Use +/- to change timeout, r to toggle remember paths)\nEsc: Save & Return", app.config.clipboard_timeout, if app.config.remember_paths { "Yes" } else { "No" });
    let p = Paragraph::new(text).block(Block::default().borders(Borders::NONE));
    let inner = Layout::default().direction(Direction::Vertical).margin(2).constraints([Constraint::Min(0)].as_ref()).split(area);
    f.render_widget(p, inner[0]);
}

fn render_password_generator(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 40, f.area());
    f.render_widget(Clear, area);

    let block = Block::default().title(" Password Generator ").borders(Borders::ALL).border_type(BorderType::Rounded);
    f.render_widget(block, area);

    let chunks = Layout::default().direction(Direction::Vertical).margin(2).constraints([Constraint::Length(3), Constraint::Length(3), Constraint::Min(0)]).split(area);

    let generated_block = Paragraph::new(app.generated_password.as_str()).block(Block::default().title("Generated Password").borders(Borders::ALL).border_type(BorderType::Rounded));
    f.render_widget(generated_block, chunks[0]);

    let hint = Paragraph::new("Enter: Regenerate • c: Copy & Close • Esc: Cancel").style(Style::default().fg(Color::Gray));
    f.render_widget(hint, chunks[2]);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage((100u16.saturating_sub(percent_y)) / 2), Constraint::Percentage(percent_y), Constraint::Percentage((100u16.saturating_sub(percent_y)) / 2)])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage((100u16.saturating_sub(percent_x)) / 2), Constraint::Percentage(percent_x), Constraint::Percentage((100u16.saturating_sub(percent_x)) / 2)])
        .split(popup_layout[1])[1]
}
