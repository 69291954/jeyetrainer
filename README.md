# jEyeTrainer

An eye exercise tool that trains smooth pursuit, saccadic movement, and peripheral awareness through animated visual targets. Available as a single HTML file or as a native desktop application for Linux and Windows.

| Idle | Running |
|---|---|
| ![Idle](screenshots/main.png) | ![Running](screenshots/running.png) |

---

## Downloads

| Platform | Version | Format |
|---|---|---|
| Linux (x86_64) | latest | native binary (no install) |
| Windows (x86_64) | latest | `.exe` (no install) |
| Any OS with a browser | latest | `jeyetrainer.html` |

Grab the latest build from the [Releases](../../releases/latest) page.

---

## Versions

### HTML (`jeyetrainer.html`)
Open directly in any modern browser — no server or install required. Settings are stored in the browser's localStorage and can be exported/imported as JSON.

### Native Desktop (`jeyetrainer-rs/`)
A native build using Rust and [eframe](https://github.com/emilk/egui/tree/master/crates/eframe). Built for Linux and Windows via GitHub Actions on every push to main.

**Advantages of the Rust version over the HTML version:**

- **No browser required** — runs as a standalone window, no tab clutter, no browser UI
- **Consistent frame timing** — uses the OS compositor directly, not subject to browser throttling or background tab limits
- **Lower latency** — no JavaScript engine overhead; physics runs natively compiled
- **Persistent settings out of the box** — stored in the OS app data directory, not tied to a browser profile
- **Fullscreen-friendly** — the window can go truly fullscreen without browser chrome
- **No network dependency** — works fully offline with no caveats

---

## Features

- **9 training scenarios** selectable and combinable in rotation
- **Per-scenario speed and acceleration modifiers** (via the gear icon next to each scenario)
- **Configurable session timer** (15–120 seconds); auto-advances to the next active scenario
- **Global controls** for top speed (px/s) and acceleration (px/s²)
- **Target customization**: size, color, and background color
- **Control panel fades** during training and reappears on hover

---

## Scenarios

| Scenario | Description |
|---|---|
| **Zig-Zag** | Target sweeps horizontally while accelerating up and down, creating a diagonal zig-zag path. |
| **Horizontal** | Target moves left and right along the center line, accelerating and braking smoothly. |
| **Circular** | Target traces a full circle. Direction reverses at the halfway point of the session timer. |
| **Figure Eight** | Target follows a Lissajous figure-eight path across the screen. |
| **The Rectangle** | Target travels between the four corners of the screen in a random order. |
| **Saccadic Jumps** | Target teleports to random positions at intervals, training rapid refixation (saccades). Jump rate scales with speed setting. |
| **Random Bounce** | Target bounces around the screen like a billiard ball at a constant speed. |
| **Wide Focus** | Slow zig-zag main target with peripheral digit distractors that fade in and out around it, training divided attention. |
| **Multi-Ball Chaos** | One red target ball and eight orange distractor balls move independently, all bouncing off walls and each other with elastic collisions. |

---

## Controls

| Control | Effect |
|---|---|
| Timer slider | Session duration per scenario (15–120 s) |
| Top Speed | Maximum velocity of the target in px/s |
| Accel | How quickly the target reaches top speed (px/s²); disabled for non-physics scenarios |
| Scenario checkboxes | Which scenarios are included in the auto-rotation |
| ⚙️ (per scenario) | Individual speed and acceleration multipliers (50–150%) |
| ⚙️ (top right) | Global settings: target size, colors, config export/import (HTML) |
| START / STOP | Begin or end the session |

---

## Building from Source

```bash
cd jeyetrainer-rs
cargo build --release
# binary: target/release/jeyetrainer (Linux) or target/release/jeyetrainer.exe (Windows)
```

Requires Rust stable. On Linux, also install:
```bash
sudo apt-get install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxkbcommon-dev libssl-dev libfontconfig1-dev libwayland-dev
```
