mod brew;

use brew::{load_installed_packages, search_package, get_recommendations, BrewPackage};
use std::{error::Error, io};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout, Alignment},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Tabs, Wrap},
    Terminal,
};
use copypasta::{ClipboardContext, ClipboardProvider};

#[derive(Copy, Clone, Debug, PartialEq)]
enum Tab {
    Installed,
    Recommended,
    Search,
}

struct App {
    active_tab: Tab,
    installed_packages: Vec<BrewPackage>,
    recommended_packages: Vec<BrewPackage>,
    search_query: String,
    search_results: Vec<BrewPackage>,
    list_state: ListState,
    input_mode: bool,
    status_message: Option<String>,
    loading: bool,
    clipboard: Option<ClipboardContext>,
}

impl App {
    fn new() -> Self {
        let clipboard = ClipboardContext::new().ok();
        let installed = load_installed_packages().unwrap_or_default();
        let recommended = get_recommendations(&installed);
        
        let mut list_state = ListState::default();
        if !installed.is_empty() {
            list_state.select(Some(0));
        }

        Self {
            active_tab: Tab::Installed,
            installed_packages: installed,
            recommended_packages: recommended,
            search_query: String::new(),
            search_results: Vec::new(),
            list_state,
            input_mode: false,
            status_message: None,
            loading: false,
            clipboard,
        }
    }

    fn refresh_installed(&mut self) {
        if let Ok(installed) = load_installed_packages() {
            self.installed_packages = installed;
            self.recommended_packages = get_recommendations(&self.installed_packages);
            // Refresh search results installation status if any
            for res in &mut self.search_results {
                res.is_installed = self.installed_packages.iter().any(|pkg| pkg.name == res.name);
            }
        }
    }

    fn get_current_list(&self) -> &[BrewPackage] {
        match self.active_tab {
            Tab::Installed => &self.installed_packages,
            Tab::Recommended => &self.recommended_packages,
            Tab::Search => &self.search_results,
        }
    }

    fn next_item(&mut self) {
        let list = self.get_current_list();
        if list.is_empty() {
            self.list_state.select(None);
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => {
                if i >= list.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    fn prev_item(&mut self) {
        let list = self.get_current_list();
        if list.is_empty() {
            self.list_state.select(None);
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => {
                if i == 0 {
                    list.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    fn switch_tab(&mut self, tab: Tab) {
        self.active_tab = tab;
        self.list_state.select(None);
        let list = self.get_current_list();
        if !list.is_empty() {
            self.list_state.select(Some(0));
        }
        self.input_mode = tab == Tab::Search && self.search_results.is_empty();
        self.status_message = None;
    }

    fn copy_command(&mut self) {
        let list = self.get_current_list();
        let selected = match self.list_state.selected() {
            Some(i) if i < list.len() => &list[i],
            _ => {
                self.status_message = Some("No package selected".to_string());
                return;
            }
        };

        let cmd = if selected.is_installed {
            format!("brew uninstall {}", selected.name)
        } else {
            format!("brew install {}", selected.name)
        };

        if let Some(ref mut ctx) = self.clipboard {
            if ctx.set_contents(cmd.clone()).is_ok() {
                self.status_message = Some(format!("Copied to clipboard: {}", cmd));
            } else {
                self.status_message = Some(format!("Failed to copy. Command: {}", cmd));
            }
        } else {
            self.status_message = Some(format!("Clipboard unavailable. Command: {}", cmd));
        }
    }

    fn perform_search(&mut self) {
        if self.search_query.trim().is_empty() {
            return;
        }
        self.loading = true;
        self.status_message = Some("Searching...".to_string());
        
        match search_package(&self.search_query) {
            Ok(mut pkgs) => {
                for pkg in &mut pkgs {
                    pkg.is_installed = self.installed_packages.iter().any(|p| p.name == pkg.name);
                }
                self.search_results = pkgs;
                self.list_state.select(None);
                if !self.search_results.is_empty() {
                    self.list_state.select(Some(0));
                    self.status_message = Some(format!("Found {} results", self.search_results.len()));
                } else {
                    self.status_message = Some("No packages found".to_string());
                }
            }
            Err(e) => {
                self.status_message = Some(format!("Search error: {}", e));
            }
        }
        self.loading = false;
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run event loop
    let mut app = App::new();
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

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if app.input_mode {
                    match key.code {
                        KeyCode::Enter => {
                            app.perform_search();
                            app.input_mode = false;
                        }
                        KeyCode::Char(c) => {
                            app.search_query.push(c);
                        }
                        KeyCode::Backspace => {
                            app.search_query.pop();
                        }
                        KeyCode::Esc => {
                            app.input_mode = false;
                        }
                        _ => {}
                    }
                } else {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Char('Q') => {
                            // Check if modifiers are pressed to prevent override, e.g. Ctrl-C
                            if !key.modifiers.contains(KeyModifiers::CONTROL) {
                                return Ok(());
                            }
                        }
                        KeyCode::Tab => {
                            let next_tab = match app.active_tab {
                                Tab::Installed => Tab::Recommended,
                                Tab::Recommended => Tab::Search,
                                Tab::Search => Tab::Installed,
                            };
                            app.switch_tab(next_tab);
                        }
                        KeyCode::Char('1') => {
                            app.switch_tab(Tab::Installed);
                        }
                        KeyCode::Char('2') => {
                            app.switch_tab(Tab::Recommended);
                        }
                        KeyCode::Char('3') => {
                            app.switch_tab(Tab::Search);
                        }
                        KeyCode::Char('s') | KeyCode::Char('S') if app.active_tab == Tab::Search => {
                            app.input_mode = true;
                            app.status_message = None; // clear status message so the custom input mode helper is visible
                        }
                        KeyCode::Char('r') | KeyCode::Char('R') => {
                            app.status_message = Some("Refreshing packages...".to_string());
                            app.refresh_installed();
                            app.status_message = Some("Refreshed successfully!".to_string());
                        }
                        KeyCode::Char('c') | KeyCode::Char('C') => {
                            app.copy_command();
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            app.next_item();
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            app.prev_item();
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

fn ui(f: &mut ratatui::Frame, app: &mut App) {
    let size = f.size();

    // Vertical layout: Header / Main / Footer
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Tabs/Header
            Constraint::Min(10),   // Content area
            Constraint::Length(3), // Status/Footer
        ])
        .split(size);

    // Header with Tabs
    let tab_titles = vec!["[1] Installed", "[2] Recommended", "[3] Search"];
    let tab_index = match app.active_tab {
        Tab::Installed => 0,
        Tab::Recommended => 1,
        Tab::Search => 2,
    };
    let tabs = Tabs::new(tab_titles)
        .block(Block::default().borders(Borders::BOTTOM).title(" 🍻 Homebrew TUI Dashboard "))
        .select(tab_index)
        .style(Style::default().fg(Color::Cyan))
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(tabs, chunks[0]);

    // Main section: Split horizontally for List vs Details
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(chunks[1]);

    // Left pane content
    let (items, list_title) = {
        let current_list = app.get_current_list();
        let list_title = match app.active_tab {
            Tab::Installed => format!(" Installed ({}) ", current_list.len()),
            Tab::Recommended => " Recommended ".to_string(),
            Tab::Search => " Results ".to_string(),
        };

        let items: Vec<ListItem> = current_list
            .iter()
            .map(|pkg| {
                let prefix = if let Some(ref cat) = pkg.category {
                    format!("[{}] ", cat)
                } else if pkg.is_cask {
                    "[Cask] ".to_string()
                } else {
                    "".to_string()
                };

                let status_indicator = if pkg.is_installed { "✓" } else { " " };
                ListItem::new(format!(" [{}] {}{}", status_indicator, prefix, pkg.name))
            })
            .collect();
        (items, list_title)
    };

    if app.active_tab == Tab::Search {
        // If search, split left pane into search bar and search results list
        let search_left_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(2)])
            .split(main_chunks[0]);

        // Search Input Bar
        let search_style = if app.input_mode {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::DarkGray)
        };
        let search_title = if app.input_mode {
            " Searching (Press Enter to query) "
        } else {
            " Search Query (Press 's' to type) "
        };
        let search_bar = Paragraph::new(app.search_query.as_str())
            .block(Block::default().borders(Borders::ALL).title(search_title).border_style(search_style));
        f.render_widget(search_bar, search_left_chunks[0]);

        // Search Results List
        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).title(" Results "))
            .highlight_style(
                Style::default()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            );
        f.render_stateful_widget(list, search_left_chunks[1], &mut app.list_state);
    } else {
        // Installed or Recommended lists
        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).title(list_title))
            .highlight_style(
                Style::default()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            );
        f.render_stateful_widget(list, main_chunks[0], &mut app.list_state);
    }

    // Right pane: Details
    let selected_pkg = app.list_state.selected().and_then(|i| {
        let current_list = app.get_current_list();
        if i < current_list.len() {
            Some(current_list[i].clone())
        } else {
            None
        }
    });

    if let Some(pkg) = selected_pkg {
        let install_status = if pkg.is_installed {
            Span::styled("Installed ✓", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
        } else {
            Span::styled("Not Installed", Style::default().fg(Color::LightRed))
        };

        let pkg_type = if pkg.is_cask { "Cask (GUI App)" } else { "Formula (CLI Utility)" };

        let mut detail_text = vec![
            Line::from(vec![
                Span::styled("Name: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(&pkg.name, Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::styled("Type: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(pkg_type),
            ]),
            Line::from(vec![
                Span::styled("Version: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(&pkg.version),
            ]),
            Line::from(vec![
                Span::styled("Status: ", Style::default().add_modifier(Modifier::BOLD)),
                install_status,
            ]),
            Line::from(vec![
                Span::styled("Homepage: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(&pkg.homepage, Style::default().fg(Color::Blue)),
            ]),
            Line::from(""),
            Line::from(Span::styled("Description:", Style::default().add_modifier(Modifier::BOLD))),
            Line::from(pkg.description.as_str()),
            Line::from(""),
        ];

        // Terminal Command display section
        let (cmd_title, cmd_val, action_desc) = if pkg.is_installed {
            (
                "Uninstall Command:",
                format!("brew uninstall {}", pkg.name),
                "Press [C] to copy this uninstall command to your clipboard."
            )
        } else {
            (
                "Install Command:",
                format!("brew install {}", pkg.name),
                "Press [C] to copy this install command to your clipboard."
            )
        };

        detail_text.push(Line::from(Span::styled(cmd_title, Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))));
        detail_text.push(Line::from(Span::styled(format!("  {}", cmd_val), Style::default().fg(Color::LightGreen))));
        detail_text.push(Line::from(""));
        detail_text.push(Line::from(Span::styled(action_desc, Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC))));

        let details = Paragraph::new(detail_text)
            .block(Block::default().borders(Borders::ALL).title(" Package Details "))
            .wrap(Wrap { trim: true });
        f.render_widget(details, main_chunks[1]);
    } else {
        let details = Paragraph::new("Select a package to view its details, purpose, and commands.")
            .block(Block::default().borders(Borders::ALL).title(" Package Details "))
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true });
        f.render_widget(details, main_chunks[1]);
    }

    // Footer with Instructions & Status Message
    let footer_text = if app.input_mode {
        Line::from(vec![
            Span::styled("Search Input Mode: ", Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)),
            Span::raw("[Esc] Exit Input | [Enter] Search | [Backspace] Delete"),
        ])
    } else if let Some(ref status) = app.status_message {
        Line::from(vec![
            Span::styled("Status: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(status, Style::default().fg(Color::Green)),
        ])
    } else {
        let mut spans = vec![
            Span::raw("[1/2/3] Tabs | "),
            Span::raw("[Tab] Cycle | "),
            Span::raw("[↑/↓] Select | "),
            Span::raw("[C] Copy Command | "),
            Span::raw("[R] Refresh | "),
        ];
        if app.active_tab == Tab::Search {
            spans.push(Span::raw("[S] Search | "));
        }
        spans.push(Span::raw("[Q] Quit"));
        Line::from(spans)
    };

    let footer = Paragraph::new(footer_text)
        .block(Block::default().borders(Borders::ALL).title(" Control Bar "))
        .alignment(Alignment::Center);
    f.render_widget(footer, chunks[2]);
}
