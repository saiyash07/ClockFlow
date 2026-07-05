use crate::simulator::{Simulator, PathType, RequestType};
use ratatui::{
    layout::{Constraint, Direction as LayoutDirection, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Row, Table, Wrap},
    Frame,
};

pub fn draw_ui(f: &mut Frame, sim: &mut Simulator) {
    let chunks = Layout::default()
        .direction(LayoutDirection::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Length(12), // Visualizer Animation Area
            Constraint::Length(10), // Stats & Metaphor Table
            Constraint::Min(4),     // Explanation & Info
            Constraint::Length(2),  // Controls
        ])
        .split(f.size());

    // 1. Header
    let header_text = vec![
        Line::from(vec![
            Span::styled(" ⚡ THE DATA FLOW SIMULATOR ⚡ ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::styled(" [The Clock Cycle & Latency Visualizer] ", Style::default().fg(Color::Cyan)),
            if sim.is_paused {
                Span::styled(" (PAUSED) ", Style::default().fg(Color::Red).add_modifier(Modifier::SLOW_BLINK))
            } else {
                Span::styled(" (RUNNING @ ", Style::default().fg(Color::Green))
            },
            if !sim.is_paused {
                Span::styled(format!("{} Hz)", sim.sim_speed_hz), Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
            } else {
                Span::raw("")
            }
        ])
    ];
    let header = Paragraph::new(header_text)
