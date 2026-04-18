# Web Eye Trainer

A browser-based eye exercise tool that trains smooth pursuit, saccadic movement, and peripheral awareness through animated visual targets.

Open `eyetrainer.html` directly in any modern browser — no server or install required.

---

## Features

- **9 training scenarios** selectable and combinable in rotation
- **Per-scenario speed and acceleration modifiers** (via the gear icon next to each scenario)
- **Configurable session timer** (15–120 seconds); auto-advances to the next active scenario
- **Global controls** for top speed (px/s) and acceleration (px/s²)
- **Target customization**: size, color, and background color
- **Settings persistence** via localStorage; export/import as JSON
- **Minimizing control panel** while training (fades out, reappears on hover)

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
| ⚙️ (top right) | Global settings: target size, colors, config export/import |
| START / STOP | Begin or end the session |
