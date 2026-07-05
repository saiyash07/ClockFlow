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
