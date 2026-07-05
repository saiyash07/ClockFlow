// App entrypoint and keyboard loop
mod simulator;
mod ui;

use crate::simulator::{Simulator, Scenario};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use std::{
    error::Error,
    io,
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn Error>> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create simulator
    let mut sim = Simulator::new();

    let res = run_app(&mut terminal, &mut sim);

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

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    sim: &mut Simulator,
) -> io::Result<()> {
    let mut last_tick = Instant::now();
    loop {
        terminal.draw(|f| ui::draw_ui(f, sim))?;

        // Calculate timeout based on simulator speed
        let tick_duration = Duration::from_millis((1000 / sim.sim_speed_hz).max(10) as u64);
        let timeout = tick_duration
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::from_secs(0));

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        return Ok(());
                    }
                    KeyCode::Char(' ') => {
                        sim.is_paused = !sim.is_paused;
                    }
                    KeyCode::Char('+') | KeyCode::Char('=') => {
                        if sim.sim_speed_hz < 100 {
                            sim.sim_speed_hz += 1;
                        }
                    }
                    KeyCode::Char('-') | KeyCode::Char('_') => {
                        if sim.sim_speed_hz > 1 {
                            sim.sim_speed_hz -= 1;
                        }
                    }
                    KeyCode::Char('c') | KeyCode::Char('C') => {
                        sim.cache_enabled = !sim.cache_enabled;
                    }
                    KeyCode::Up => {
                        let next_scenario = match sim.current_scenario {
                            Scenario::OpenBrowser => Scenario::LoadGame,
                            Scenario::SaveLargeFile => Scenario::OpenBrowser,
                            Scenario::MathLoop => Scenario::SaveLargeFile,
                            Scenario::LoadGame => Scenario::MathLoop,
                        };
                        sim.load_scenario(next_scenario);
                    }
                    KeyCode::Down => {
                        let next_scenario = match sim.current_scenario {
                            Scenario::OpenBrowser => Scenario::SaveLargeFile,
                            Scenario::SaveLargeFile => Scenario::MathLoop,
                            Scenario::MathLoop => Scenario::LoadGame,
                            Scenario::LoadGame => Scenario::OpenBrowser,
                        };
                        sim.load_scenario(next_scenario);
                    }
                    _ => {}
                }
            }
        }

        if last_tick.elapsed() >= tick_duration {
            sim.tick();
            last_tick = Instant::now();
        }
    }
}
