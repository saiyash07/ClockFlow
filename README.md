# ⚡ ClockFlow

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
