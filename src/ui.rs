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
