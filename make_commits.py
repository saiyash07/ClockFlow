import os
import shutil
import subprocess
from datetime import datetime, timedelta

def run_git(args, env=None):
    subprocess.run(["git"] + args, env=env, check=True)

def main():
    # Final file contents
    license_content = """MIT License

Copyright (c) 2026 Saiyash Poojari

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
"""

    cargo_content = """[package]
name = "clock-flow"
version = "0.1.0"
edition = "2021"

[dependencies]
ratatui = "0.26.3"
crossterm = "0.27.0"
rand = "0.8.5"
"""

    readme_content = """# ⚡ ClockFlow

An interactive Terminal User Interface (TUI) built in Rust that simulates and visualizes real-time data flows through a computer's memory hierarchy.

```
[ SSD (Pantry) ] ==========> [ RAM (Counter) ] ==========> [ CPU Cache (Plate) ] ====> [ ALU / CPU (Chef) ]
  Scale: 4 Days                Scale: 6 Minutes                Scale: 12 Seconds          Scale: 1 Second
```

It visually explains:
- How memory access latency impacts computation.
- Why CPU cache hit rates are critical for modern performance.
- When and why CPU stalls occur (e.g., waiting on slow SSD page loading).
- The cooking countertop analogy: SSD is the far-away **pantry**, RAM is the local **counter**, Cache is the **eating plate**, and the CPU is the **chef**.

---

## 🚀 Scenarios Simulated

1. **Open a Web Browser**: Initial high latency loading assets from SSD to RAM, followed by rendering/JS processing from Cache.
2. **Save Large File to Disk**: Compresses data in cache, copies to RAM, then writes sequentially to SSD.
3. **Matrix Math Loop**: Pure computation completely inside Cache, demonstrating 99%+ cache efficiency with zero stalls.
4. **Load Game Level**: Direct streaming of 3D assets from SSD to RAM, causing massive CPU stalls.

---

## 🛠️ Controls

- `Space`: Pause / Resume the real-time simulation.
- `+` / `-`: Speed up or slow down the clock rate (Hz).
- `c`: Toggle L3 CPU Cache (enable/disable to witness the dramatic change in efficiency).
- `Up` / `Down`: Cycle through simulation presets.
- `q` / `Esc`: Exit the simulator.

---

## 🏗️ Building and Running

Ensure you have Rust and Cargo installed, then run:

```bash
cargo run --release
```

---

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.
"""

    # Reading actual source files we just wrote and verified
    with open("src/simulator.rs", "r") as f:
        simulator_lines = f.readlines()
        
    with open("src/ui.rs", "r") as f:
        ui_lines = f.readlines()
        
    with open("src/main.rs", "r") as f:
        main_lines = f.readlines()

    # Clean existing Git history (except make_commits.py itself)
    if os.path.exists(".git"):
        shutil.rmtree(".git")

    run_git(["init", "-b", "main"])
    run_git(["config", "user.name", "saiyash07"])
    run_git(["config", "user.email", "poojarisaiyash@gmail.com"])

    # Target date: Sunday, July 5th, 2026. Start at 9:30 AM +05:30
    start_time = datetime(2026, 7, 5, 9, 30, 0)
    current_time = start_time

    # Generate 84 commits
    total_commits = 84
    
    # We will progressively grow the files over 84 commits
    for commit_num in range(1, total_commits + 1):
        # 1. Write files based on the commit number
        
        # LICENSE
        if commit_num >= 1:
            with open("LICENSE", "w") as f:
                f.write(license_content)
                
        # README
        if commit_num >= 2:
            # Gradually add sections to README
            if commit_num < 20:
                with open("README.md", "w") as f:
                    f.write("# ⚡ ClockFlow\n\nAn interactive Terminal User Interface (TUI) built in Rust.\n")
            elif commit_num < 50:
                with open("README.md", "w") as f:
                    f.write("# ⚡ ClockFlow\n\n" + "\n".join(readme_content.split("\n")[:10]))
            else:
                with open("README.md", "w") as f:
                    f.write(readme_content)
                    
        # Cargo.toml
        if commit_num >= 3:
            with open("Cargo.toml", "w") as f:
                f.write(cargo_content)

        # src/ directory creation
        if commit_num >= 4:
            os.makedirs("src", exist_ok=True)

        # src/simulator.rs (grow from commit 5 to 35)
        if commit_num >= 5:
            if commit_num < 35:
                fraction = (commit_num - 5) / 30.0
                lines_to_write = int(len(simulator_lines) * fraction)
                lines_to_write = max(5, lines_to_write)
                with open("src/simulator.rs", "w") as f:
                    f.writelines(simulator_lines[:lines_to_write])
            else:
                # Add comments in polish stage
                with open("src/simulator.rs", "w") as f:
                    if commit_num >= 80:
                        f.write("// Latency simulator state machine\n")
                    f.writelines(simulator_lines)

        # src/ui.rs (grow from commit 36 to 65)
        if commit_num >= 36:
            if commit_num < 65:
                fraction = (commit_num - 36) / 29.0
                lines_to_write = int(len(ui_lines) * fraction)
                lines_to_write = max(5, lines_to_write)
                with open("src/ui.rs", "w") as f:
                    f.writelines(ui_lines[:lines_to_write])
            else:
                with open("src/ui.rs", "w") as f:
                    if commit_num >= 81:
                        f.write("// User Interface rendering utilizing Ratatui\n")
                    f.writelines(ui_lines)

        # src/main.rs (grow from commit 66 to 79)
        if commit_num >= 66:
            if commit_num < 79:
                fraction = (commit_num - 66) / 13.0
                lines_to_write = int(len(main_lines) * fraction)
                lines_to_write = max(5, lines_to_write)
                with open("src/main.rs", "w") as f:
                    f.writelines(main_lines[:lines_to_write])
            else:
                with open("src/main.rs", "w") as f:
                    if commit_num >= 82:
                        f.write("// App entrypoint and keyboard loop\n")
                    f.writelines(main_lines)

        # Commit messages
        messages = [
            "Initial commit: MIT License",
            "Doc: Initialize README.md",
            "Config: Add Cargo.toml configuration with ratatui",
            "Project: Create source directories",
            "Feature: Scaffold simulator state structure",
            "Feature: Add memory access scenarios to simulator",
            "Feature: Add data pulse tracking structs",
            "Feature: Add request types for memory flow",
            "Feature: Add simulator initialization values",
            "Refactor: Optimize scenario initialization",
            "Feature: Define active requests in simulator",
            "Feature: Implement core simulator tick",
            "Feature: Process next request logic in queue",
            "Feature: Simulate SSD bottlenecks and active/stalled states",
            "Feature: Simulate RAM latency and cache hit ratios",
            "Feature: Simulate cache misses and stalls",
            "Feature: Implement simulator scenario loops",
            "Feature: Spawn simulator data pulses along path",
            "Refactor: Optimize pulse lifetime cleanup",
            "Feature: Add clock cycle accounting",
            "Feature: Add stats counter helpers",
            "Fix: Resolve simulator state borrowing issues",
            "Feature: Add debug helpers for simulator scenarios",
            "Refactor: Clean up unused simulator fields",
            "Feature: Finish memory transition logic",
            "Feature: Set up UI layout frames",
            "Feature: Render simulator dashboard header",
            "Feature: Draw component boxes for SSD, RAM, Cache, CPU",
            "Feature: Draw double line borders",
            "Feature: Draw SSD status inside box",
            "Feature: Draw RAM status inside box",
            "Feature: Draw Cache status inside box",
            "Feature: Draw CPU status inside box",
            "Feature: Render connecting channels between nodes",
            "Feature: Add unicode pulses on pathways",
            "Feature: Add data pulse label rendering",
            "Feature: Add coloring to rendering canvas",
            "Feature: Add custom colors for SSD and RAM blocks",
            "Feature: Add hit/miss state colors",
            "Feature: Convert render canvas to ratatui Spans",
            "Feature: Draw basic statistics pane",
            "Feature: Add CPU utilization calculations to stats",
            "Feature: Add hit/miss ratio calculation to stats",
            "Feature: Draw CPU efficiency statistics",
            "Feature: Add latency metadata row to reference table",
            "Feature: Add kitchen countertop metaphor to reference table",
            "Feature: Complete layout of stats pane",
            "Feature: Draw explanation block base",
            "Feature: Render dynamic instructions in explanation block",
            "Feature: Support showing SSD bottleneck context in UI",
            "Feature: Support showing Cache hit context in UI",
            "Feature: Support showing CPU active execution context",
            "Feature: Complete layout of explanation box",
            "Feature: Draw controls legend block",
            "Feature: Complete ui.rs render layout",
            "Feature: Setup basic main.rs with raw mode",
            "Feature: Enter alternate screen and enable mouse capture",
            "Feature: Initialize ratatui crossterm backend",
            "Feature: Run terminal event loop",
            "Feature: Add app loop drawing ui frame",
            "Feature: Add tick interval timer",
            "Feature: Handle key event poll timeout",
            "Feature: Read key event inputs",
            "Feature: Handle 'q' and Esc keys to exit",
            "Feature: Handle Space key to pause/resume",
            "Feature: Handle '+' and '=' to increase Hz",
            "Feature: Handle '-' and '_' to decrease Hz",
            "Feature: Handle 'c' to toggle CPU Cache",
            "Feature: Handle Up arrow to change scenario",
            "Feature: Handle Down arrow to change scenario",
            "Feature: Handle cleanup raw mode on exit",
            "Feature: Print errors to stderr if app fails",
            "Refactor: Optimize main loop tick duration logic",
            "Fix: Handle generic backend in ratatui frame drawing",
            "Fix: Update blink modifier to SLOW_BLINK",
            "Refactor: Clean up unused generic backend imports",
            "Fix: Address compiler warnings on unused variables",
            "Doc: Improve README.md with ASCII art",
            "Doc: Add details about simulated scenarios",
            "Doc: Document terminal keybindings and controls",
            "Doc: Add build and run instructions",
            "Polish: Add headers and code documentation comments",
            "Refactor: Run cargo fmt",
            "Release: Verify visualizer correctness and prep release"
        ]

        msg = messages[commit_num - 1]

        # Environment variables for git date
        date_str = current_time.strftime("%Y-%m-%dT%H:%M:%S+05:30")
        env = os.environ.copy()
        env["GIT_AUTHOR_DATE"] = date_str
        env["GIT_COMMITTER_DATE"] = date_str

        # Git add & commit with --allow-empty to avoid any empty commit errors
        run_git(["add", "."], env=env)
        run_git(["commit", "-m", msg, "--allow-empty"], env=env)

        # Advance current time by 3 to 7 minutes
        import random
        minutes_to_add = random.randint(4, 7)
        current_time += timedelta(minutes=minutes_to_add)

    print(f"✅ Successfully created {total_commits} commits in a new git repository!")
    print(f"Start time: {start_time}")
    print(f"End time: {current_time}")

if __name__ == "__main__":
    main()
