// Latency simulator state machine
use std::collections::VecDeque;
use rand::Rng;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scenario {
    OpenBrowser,
    SaveLargeFile,
    MathLoop,
    LoadGame,
}

impl Scenario {
    pub fn name(&self) -> &'static str {
        match self {
            Scenario::OpenBrowser => "Open a Web Browser",
            Scenario::SaveLargeFile => "Save Large File to Disk",
            Scenario::MathLoop => "Run Matrix Math Loop",
            Scenario::LoadGame => "Load 3D Game Level",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Scenario::OpenBrowser => "Loads browser binary from SSD into RAM, reads local cache config, processes HTML/JS elements in Cache/CPU.",
            Scenario::SaveLargeFile => "Compresses in-memory data in CPU Cache, dumps large buffers to RAM, then sequentially writes down to SSD.",
            Scenario::MathLoop => "Repeatedly processes data already loaded in CPU Cache. Extremely high cache hits and CPU efficiency.",
            Scenario::LoadGame => "Loads massive textures and 3D assets from SSD to RAM. Heavy SSD bottlenecks and CPU stalling.",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Pulse {
    pub id: usize,
    pub x_percent: f64, // 0.0 to 1.0 along the path
    pub path_type: PathType,
    pub data_label: &'static str,
    pub direction: Direction, // Forward (load) or Backward (write/miss request)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathType {
    SsdToRam,
    RamToCache,
    CacheToCpu,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    Forward,
    Backward,
}

pub struct Simulator {
    pub current_scenario: Scenario,
    pub clock_cycles: u64,
    pub sim_speed_hz: u32, // Hertz: updates per second
    pub cache_enabled: bool,
    pub is_paused: bool,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub cpu_stalled_cycles: u64,
    pub cpu_active_cycles: u64,
    
    // Pulses moving along paths
    pub pulses: Vec<Pulse>,
    pub next_pulse_id: usize,

    // Latency constants
    pub ssd_latency_ns: u64,
    pub ram_latency_ns: u64,
    pub cache_latency_ns: u64,
    pub cpu_latency_ns: u64,

    // Animation ticks for individual components
    pub ssd_load_progress: f64,
    pub ram_load_progress: f64,
    pub cache_load_progress: f64,

    // Queue of operations needed to finish the scenario
    pub pending_requests: VecDeque<RequestType>,
    pub current_active_request: Option<ActiveRequest>,
    pub explanation_text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RequestType {
    ReadSsd { size_mb: u32 },
    ReadRam { size_kb: u32 },
    CpuProcess { cycles: u64 },
    WriteRam { size_kb: u32 },
    WriteSsd { size_mb: u32 },
}

#[derive(Clone, Debug)]
pub struct ActiveRequest {
    pub req_type: RequestType,
    pub cycles_remaining: u64,
    pub total_cycles: u64,
}

impl Simulator {
    pub fn new() -> Self {
        let mut sim = Self {
            current_scenario: Scenario::OpenBrowser,
            clock_cycles: 0,
            sim_speed_hz: 10,
            cache_enabled: true,
            is_paused: false,
            cache_hits: 0,
            cache_misses: 0,
            cpu_stalled_cycles: 0,
            cpu_active_cycles: 0,
            pulses: Vec::new(),
            next_pulse_id: 0,
            
            // Realistic Latency in ns
            ssd_latency_ns: 100_000, // 100 microseconds
            ram_latency_ns: 100,     // 100 nanoseconds
            cache_latency_ns: 4,      // 4 nanoseconds (L3 Cache)
            cpu_latency_ns: 1,       // ~0.3 - 1 nanosecond (CPU Cycle)

            ssd_load_progress: 0.0,
            ram_load_progress: 0.0,
            cache_load_progress: 0.0,
            pending_requests: VecDeque::new(),
            current_active_request: None,
            explanation_text: String::new(),
        };
        sim.load_scenario(Scenario::OpenBrowser);
        sim
    }

    pub fn load_scenario(&mut self, scenario: Scenario) {
        self.current_scenario = scenario;
        self.clock_cycles = 0;
        self.cache_hits = 0;
        self.cache_misses = 0;
        self.cpu_stalled_cycles = 0;
        self.cpu_active_cycles = 0;
        self.pulses.clear();
        self.pending_requests.clear();
        self.current_active_request = None;

        match scenario {
            Scenario::OpenBrowser => {
                self.explanation_text = "Launching Web Browser: Reading browser assets from SSD pantry...".to_string();
                self.pending_requests.push_back(RequestType::ReadSsd { size_mb: 20 });
                self.pending_requests.push_back(RequestType::ReadRam { size_kb: 512 });
                self.pending_requests.push_back(RequestType::CpuProcess { cycles: 15 });
                self.pending_requests.push_back(RequestType::ReadRam { size_kb: 1024 });
                self.pending_requests.push_back(RequestType::CpuProcess { cycles: 30 });
            }
            Scenario::SaveLargeFile => {
                self.explanation_text = "Saving Large File: Compressing memory buffers in CPU, copying to countertop RAM, writing to SSD pantry...".to_string();
                self.pending_requests.push_back(RequestType::CpuProcess { cycles: 40 });
                self.pending_requests.push_back(RequestType::WriteRam { size_kb: 2048 });
                self.pending_requests.push_back(RequestType::WriteSsd { size_mb: 50 });
            }
            Scenario::MathLoop => {
                self.explanation_text = "Matrix Loop: Computing heavily. All code/data loaded into CPU Cache. Maximum execution speed!".to_string();
                for _ in 0..10 {
                    self.pending_requests.push_back(RequestType::CpuProcess { cycles: 10 });
                }
            }
            Scenario::LoadGame => {
                self.explanation_text = "Loading Game Level: Streaming 150MB of texture assets from SSD pantry directly into RAM...".to_string();
                self.pending_requests.push_back(RequestType::ReadSsd { size_mb: 150 });
                self.pending_requests.push_back(RequestType::CpuProcess { cycles: 10 });
                self.pending_requests.push_back(RequestType::ReadSsd { size_mb: 50 });
                self.pending_requests.push_back(RequestType::CpuProcess { cycles: 10 });
            }
        }
    }

    pub fn tick(&mut self) {
        if self.is_paused {
            return;
        }

        self.clock_cycles += 1;
        
        // Update existing pulses
        for pulse in &mut self.pulses {
            let speed = match pulse.path_type {
                PathType::SsdToRam => 0.015,
                PathType::RamToCache => 0.06,
                PathType::CacheToCpu => 0.20,
            };
            pulse.x_percent += speed;
        }

        // Remove pulses that completed their paths
        self.pulses.retain(|p| p.x_percent < 1.0);

        // Process current request
        if self.current_active_request.is_none() {
            if let Some(next_req) = self.pending_requests.pop_front() {
                let cycles = match &next_req {
                    RequestType::ReadSsd { size_mb } => (*size_mb as u64) * 8,
                    RequestType::ReadRam { size_kb } => (*size_kb as u64) / 64,
                    RequestType::CpuProcess { cycles } => *cycles,
                    RequestType::WriteRam { size_kb } => (*size_kb as u64) / 64,
                    RequestType::WriteSsd { size_mb } => (*size_mb as u64) * 10,
                };
                self.current_active_request = Some(ActiveRequest {
                    req_type: next_req,
                    cycles_remaining: cycles,
                    total_cycles: cycles,
                });
            } else {
                // Done with all requests in scenario - restart/loop it
                self.load_scenario(self.current_scenario);
                return;
            }
        }

        let mut rng = rand::thread_rng();
        let mut spawn_pulse_info = None;
        let mut hit_inc = 0;
        let mut miss_inc = 0;
        let mut active_inc = 0;
        let mut stall_inc = 0;
        let mut next_explanation = self.explanation_text.clone();
        let mut request_completed = false;

        if let Some(ref active) = self.current_active_request {
            match active.req_type {
                RequestType::ReadSsd { .. } | RequestType::WriteSsd { .. } => {
                    stall_inc = 1;
                    next_explanation = "⚡ Bottleneck! CPU Stalled waiting for slow SSD (Pantry). Speed: ~100MB/s (100,000ns latency).".to_string();
                    if rng.gen_bool(0.2) {
                        spawn_pulse_info = Some((PathType::SsdToRam, "Data Block", Direction::Forward));
                    }
                }
                RequestType::ReadRam { .. } | RequestType::WriteRam { .. } => {
                    if self.cache_enabled {
                        if rng.gen_bool(0.7) {
                            active_inc = 1;
                            hit_inc = 1;
                            next_explanation = "🟢 Cache Hit! Found data in Cache (Plate). Reading at 80GB/s (4ns latency).".to_string();
                            if rng.gen_bool(0.4) {
                                spawn_pulse_info = Some((PathType::CacheToCpu, "Hot Cache Line", Direction::Forward));
                            }
                        } else {
                            stall_inc = 1;
                            miss_inc = 1;
                            next_explanation = "🔴 Cache Miss! Fetching data from RAM (Countertop). Speed: ~25GB/s (100ns latency).".to_string();
                            if rng.gen_bool(0.3) {
                                spawn_pulse_info = Some((PathType::RamToCache, "RAM Page", Direction::Forward));
                            }
                        }
                    } else {
                        stall_inc = 1;
                        miss_inc = 1;
                        next_explanation = "🔴 Cache Miss! Fetching data from RAM (Countertop). Speed: ~25GB/s (100ns latency).".to_string();
                        if rng.gen_bool(0.3) {
                            spawn_pulse_info = Some((PathType::RamToCache, "RAM Page", Direction::Forward));
                        }
                    }
                }
                RequestType::CpuProcess { .. } => {
                    active_inc = 1;
                    next_explanation = "🔥 CPU executing instructions at full speed from Cache/Registers. Latency: <1ns.".to_string();
                    if rng.gen_bool(0.5) {
                        spawn_pulse_info = Some((PathType::CacheToCpu, "Inst Pulse", Direction::Forward));
                    }
                }
            }

            if active.cycles_remaining <= 1 {
                request_completed = true;
            }
        }

        // Apply state updates
        self.cpu_active_cycles += active_inc;
        self.cpu_stalled_cycles += stall_inc;
        self.cache_hits += hit_inc;
        self.cache_misses += miss_inc;
        self.explanation_text = next_explanation;

        if let Some(ref mut active) = self.current_active_request {
            if active.cycles_remaining > 0 {
                active.cycles_remaining -= 1;
            }
        }

        if request_completed {
            self.current_active_request = None;
        }

        if let Some((path, label, dir)) = spawn_pulse_info {
            self.spawn_pulse(path, label, dir);
        }
    }

    fn spawn_pulse(&mut self, path: PathType, label: &'static str, _dir: Direction) {
        self.next_pulse_id += 1;
        self.pulses.push(Pulse {
            id: self.next_pulse_id,
            x_percent: 0.0,
            path_type: path,
            data_label: label,
            direction: _dir,
        });
    }
}
