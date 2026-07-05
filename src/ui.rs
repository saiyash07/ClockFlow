// User Interface rendering utilizing Ratatui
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
        .block(Block::default().borders(Borders::ALL).style(Style::default().fg(Color::DarkGray)))
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(header, chunks[0]);

    // 2. Visualizer Animation Area
    draw_visualizer(f, sim, chunks[1]);

    // 3. Stats & Metaphor Table
    draw_stats_and_metaphor(f, sim, chunks[2]);

    // 4. Explanation & Info
    draw_explanation(f, sim, chunks[3]);

    // 5. Controls
    draw_controls(f, chunks[4]);
}

fn draw_visualizer(f: &mut Frame, sim: &Simulator, area: Rect) {
    let main_block = Block::default()
        .title(" DATA PIPELINE ANIMATION ")
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::LightBlue));

    let inner_area = main_block.inner(area);
    if inner_area.height < 8 {
        f.render_widget(Paragraph::new("Terminal too small to render visualizer"), area);
        return;
    }

    // Set up component positions inside the block
    let ssd_x = 2;
    let ram_x = 24;
    let cache_x = 48;
    let cpu_x = 70;

    let width = inner_area.width as usize;
    let height = inner_area.height as usize;
    let mut canvas = vec![vec![' '; width]; height];

    // Helper to draw a box
    let draw_box = |canvas: &mut Vec<Vec<char>>, x: usize, y: usize, w: usize, h: usize, title: &str| {
        for col in x..x+w {
            canvas[y][col] = '─';
            canvas[y+h-1][col] = '─';
        }
        for row in y..y+h {
            canvas[row][x] = '│';
            canvas[row][x+w-1] = '│';
        }
        canvas[y][x] = '┌';
        canvas[y][x+w-1] = '┐';
        canvas[y+h-1][x] = '└';
        canvas[y+h-1][x+w-1] = '┘';

        // Title
        let title_chars = title.chars().collect::<Vec<char>>();
        for i in 0..title_chars.len() {
            if i + 1 < w - 2 {
                canvas[y][x + 2 + i] = title_chars[i];
            }
        }
    };

    // Draw component boxes
    draw_box(&mut canvas, ssd_x, 1, 14, 5, "SSD (Pantry)");
    draw_box(&mut canvas, ram_x, 1, 14, 5, "RAM (Counter)");
    draw_box(&mut canvas, cache_x, 1, 14, 5, "CACHE (Plate)");
    draw_box(&mut canvas, cpu_x, 1, 14, 5, "ALU / CPU");

    // Inside SSD
    let ssd_inner = "100,000 ns";
    for (i, c) in ssd_inner.chars().enumerate() {
        canvas[3][ssd_x + 2 + i] = c;
    }

    // Inside RAM
    let ram_inner = "100 ns";
    for (i, c) in ram_inner.chars().enumerate() {
        canvas[3][ram_x + 3 + i] = c;
    }

    // Inside Cache
    let cache_inner = if sim.cache_enabled { "4 ns (L3)" } else { "DISABLED" };
    for (i, c) in cache_inner.chars().enumerate() {
        canvas[3][cache_x + 2 + i] = c;
    }

    // Inside CPU Status
    let is_cpu_stalled = match &sim.current_active_request {
        Some(active) => match active.req_type {
            RequestType::ReadSsd { .. } | RequestType::WriteSsd { .. } => true,
            RequestType::ReadRam { .. } | RequestType::WriteRam { .. } => !sim.cache_enabled,
            _ => false,
        },
        None => false,
    };

    let cpu_status = if is_cpu_stalled { "STALLED" } else { "ACTIVE" };
    for (i, c) in cpu_status.chars().enumerate() {
        canvas[3][cpu_x + 3 + i] = c;
    }

    // Draw connecting pipelines (arrows)
    // SSD to RAM
    for col in (ssd_x + 14)..(ram_x) {
        canvas[3][col] = '═';
    }
    canvas[3][ram_x - 1] = '>';

    // RAM to Cache
    for col in (ram_x + 14)..(cache_x) {
        canvas[3][col] = '═';
    }
    canvas[3][cache_x - 1] = '>';

    // Cache to CPU
    for col in (cache_x + 14)..(cpu_x) {
        canvas[3][col] = '═';
    }
    canvas[3][cpu_x - 1] = '>';

    // Render pulses on top of the canvas
    for pulse in &sim.pulses {
        let (start, end, path_y) = match pulse.path_type {
            PathType::SsdToRam => (ssd_x + 14, ram_x - 1, 3),
            PathType::RamToCache => (ram_x + 14, cache_x - 1, 3),
            PathType::CacheToCpu => (cache_x + 14, cpu_x - 1, 3),
        };
        let length = end - start;
        let pos = start + ((pulse.x_percent * length as f64) as usize).min(length);
        if pos < width {
            canvas[path_y][pos] = '◆';
            // Draw a tiny text label below if room
            if path_y + 1 < height && pos + 2 < width {
                let first_char = pulse.data_label.chars().next().unwrap_or('*');
                canvas[path_y + 1][pos] = first_char;
            }
        }
    }

    // Convert canvas to Span lines
    let mut lines = Vec::new();
    for row in 0..height {
        let mut row_spans = Vec::new();
        let mut current_text = String::new();
        let mut last_color = Color::Reset;

        for col in 0..width {
            let ch = canvas[row][col];
            let color = match ch {
                '◆' => Color::Yellow,
                '┌' | '┐' | '└' | '┘' | '─' | '│' => Color::DarkGray,
                '═' | '>' => Color::DarkGray,
                _ => {
                    // Check if inside specific boxes to apply custom coloring
                    if col >= ssd_x && col < ssd_x + 14 && row >= 1 && row < 6 {
                        Color::LightRed
                    } else if col >= ram_x && col < ram_x + 14 && row >= 1 && row < 6 {
                        Color::LightYellow
                    } else if col >= cache_x && col < cache_x + 14 && row >= 1 && row < 6 {
                        if sim.cache_enabled { Color::LightGreen } else { Color::Red }
                    } else if col >= cpu_x && col < cpu_x + 14 && row >= 1 && row < 6 {
                        if is_cpu_stalled { Color::Red } else { Color::Green }
                    } else {
                        Color::Reset
                    }
                }
            };

            if color != last_color {
                if !current_text.is_empty() {
                    row_spans.push(Span::styled(current_text.clone(), Style::default().fg(last_color)));
                    current_text.clear();
                }
                last_color = color;
            }
            current_text.push(ch);
        }
        if !current_text.is_empty() {
            row_spans.push(Span::styled(current_text, Style::default().fg(last_color)));
        }
        lines.push(Line::from(row_spans));
    }

    let paragraph = Paragraph::new(lines).block(main_block);
    f.render_widget(paragraph, area);
}

fn draw_stats_and_metaphor(f: &mut Frame, sim: &Simulator, area: Rect) {
    let chunks = Layout::default()
        .direction(LayoutDirection::Horizontal)
        .constraints([
            Constraint::Percentage(45), // Statistics
            Constraint::Percentage(55), // Latency/Metaphor Legend Table
        ])
        .split(area);

    // 1. Statistics Box
    let total_cycles = sim.cpu_active_cycles + sim.cpu_stalled_cycles;
    let utilization = if total_cycles > 0 {
        (sim.cpu_active_cycles as f64 / total_cycles as f64) * 100.0
    } else {
        0.0
    };
    let hit_ratio = if sim.cache_hits + sim.cache_misses > 0 {
        (sim.cache_hits as f64 / (sim.cache_hits + sim.cache_misses) as f64) * 100.0
    } else {
        0.0
    };

    let stats_text = vec![
        Line::from(vec![
            Span::raw("• Simulation Scenario: "),
            Span::styled(sim.current_scenario.name(), Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::raw("• Simulated Clock Cycles: "),
            Span::styled(format!("{}", sim.clock_cycles), Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::raw("• CPU Busy/Active Cycles: "),
            Span::styled(format!("{}", sim.cpu_active_cycles), Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("• CPU Stalled/Idle Cycles: "),
            Span::styled(format!("{}", sim.cpu_stalled_cycles), Style::default().fg(Color::Red)),
        ]),
        Line::from(vec![
            Span::raw("• Effective CPU Efficiency: "),
            Span::styled(format!("{:.1}%", utilization), Style::default().fg(if utilization > 50.0 { Color::Green } else { Color::Red })),
        ]),
        Line::from(vec![
            Span::raw("• Cache Hit Rate: "),
            Span::styled(format!("{:.1}% (Hits: {}, Misses: {})", hit_ratio, sim.cache_hits, sim.cache_misses), Style::default().fg(Color::Yellow)),
        ]),
    ];

    let stats_widget = Paragraph::new(stats_text)
        .block(Block::default().title(" SIMULATOR STATISTICS ").borders(Borders::ALL).style(Style::default().fg(Color::White)));
    f.render_widget(stats_widget, chunks[0]);

    // 2. Metaphor Table
    let rows = vec![
        Row::new(vec![
            cell_styled("CPU Regs", Color::White, true),
            cell_styled("0.3 ns", Color::Green, false),
            cell_styled("1 Second", Color::Green, false),
            cell_styled("Eating/Hands", Color::Green, false),
        ]),
        Row::new(vec![
            cell_styled("L3 Cache", Color::White, true),
            cell_styled("4 ns", Color::Green, false),
            cell_styled("12 Seconds", Color::Green, false),
            cell_styled("Cutting Board", Color::LightGreen, false),
        ]),
        Row::new(vec![
            cell_styled("RAM", Color::White, true),
            cell_styled("100 ns", Color::Yellow, false),
            cell_styled("5 Minutes", Color::Yellow, false),
            cell_styled("Kitchen Counter", Color::Yellow, false),
        ]),
        Row::new(vec![
            cell_styled("SSD", Color::White, true),
            cell_styled("100,000 ns", Color::Red, false),
            cell_styled("4 Days", Color::Red, false),
            cell_styled("Pantry Down Hall", Color::Red, false),
        ]),
    ];

    let table = Table::new(
        rows,
        [
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(25),
            Constraint::Percentage(35),
        ],
    )
    .header(
        Row::new(vec!["Storage", "Latency", "Scaled Time", "Cooking Metaphor"])
            .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::UNDERLINED)),
    )
    .block(Block::default().title(" LATENCY SCALE REFERENCE ").borders(Borders::ALL).style(Style::default().fg(Color::Yellow)));

    f.render_widget(table, chunks[1]);
}

fn cell_styled(text: &'static str, fg: Color, bold: bool) -> Span<'static> {
    let mut style = Style::default().fg(fg);
    if bold {
        style = style.add_modifier(Modifier::BOLD);
    }
    Span::styled(text, style)
}

fn draw_explanation(f: &mut Frame, sim: &Simulator, area: Rect) {
    let explanation_block = Block::default()
        .title(" EASY EXPLANATION ")
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::Green));

    let active_desc = if let Some(active) = &sim.current_active_request {
        match active.req_type {
            RequestType::ReadSsd { .. } | RequestType::WriteSsd { .. } => {
                "The CPU needs files from the SSD. Think of this like the Chef walking all the way down the hall to the pantry to grab flour. Everything halts while we wait!"
            }
            RequestType::ReadRam { .. } | RequestType::WriteRam { .. } => {
                if sim.cache_enabled {
                    "Checking RAM. This is like grabbing tools from the kitchen counter. Faster than the pantry, but much slower than having it directly on the plate!"
                } else {
                    "With Cache disabled, every memory request goes all the way to RAM (the counter). This limits execution speed dramatically."
                }
            }
            RequestType::CpuProcess { .. } => {
                "The CPU has the data on the plate (Cache) and is crunching numbers instantly. The Chef doesn't have to wait for anything!"
            }
        }
    } else {
        "Starting next action..."
    };

    let paragraph_text = vec![
        Line::from(vec![
            Span::styled("Current Action: ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(sim.explanation_text.clone()),
        ]),
        Line::from(vec![
            Span::styled("Metaphor Context: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(active_desc),
        ]),
    ];

    let paragraph = Paragraph::new(paragraph_text)
        .block(explanation_block)
        .wrap(Wrap { trim: true });
    f.render_widget(paragraph, area);
}

fn draw_controls(f: &mut Frame, area: Rect) {
    let controls_text = Line::from(vec![
        Span::styled(" [Space] ", Style::default().fg(Color::Black).bg(Color::Cyan)),
        Span::raw(" Pause/Resume  "),
        Span::styled(" [+/-] ", Style::default().fg(Color::Black).bg(Color::Cyan)),
        Span::raw(" Adjust Hz  "),
        Span::styled(" [c] ", Style::default().fg(Color::Black).bg(Color::Cyan)),
        Span::raw(" Toggle Cache  "),
        Span::styled(" [Up/Down] ", Style::default().fg(Color::Black).bg(Color::Cyan)),
        Span::raw(" Select Scenario  "),
        Span::styled(" [q] ", Style::default().fg(Color::Black).bg(Color::Red)),
        Span::raw(" Quit"),
    ]);

    let controls = Paragraph::new(controls_text)
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(controls, area);
}
