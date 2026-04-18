#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use egui::{Color32, Pos2, Rect, Stroke};
use rand::Rng;
use serde::{Deserialize, Serialize};

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("jEyeTrainer v0.52")
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "jeyetrainer",
        options,
        Box::new(|cc| Ok(Box::new(EyeTrainer::new(cc)))),
    )
}

// ── Pattern ID ────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
enum PatternId {
    ZigZag,
    Horizontal,
    Circular,
    FigureEight,
    Rectangle,
    Jumps,
    Bounce,
    WideFocus,
    MultiBall,
}

impl PatternId {
    fn all() -> &'static [PatternId] {
        use PatternId::*;
        &[ZigZag, Horizontal, Circular, FigureEight, Rectangle, Jumps, Bounce, WideFocus, MultiBall]
    }

    fn name(self) -> &'static str {
        match self {
            PatternId::ZigZag      => "Zig-Zag",
            PatternId::Horizontal  => "Horizontal",
            PatternId::Circular    => "Circular",
            PatternId::FigureEight => "Figure Eight",
            PatternId::Rectangle   => "The Rectangle",
            PatternId::Jumps       => "Saccadic Jumps",
            PatternId::Bounce      => "Random Bounce",
            PatternId::WideFocus   => "Wide Focus",
            PatternId::MultiBall   => "Multi-Ball Chaos",
        }
    }

    fn uses_accel(self) -> bool {
        matches!(
            self,
            PatternId::ZigZag | PatternId::Horizontal | PatternId::WideFocus | PatternId::MultiBall
        )
    }
}

// ── Pattern config (per-pattern modifiers) ────────────────────────────────────

#[derive(Clone, Serialize, Deserialize)]
struct PatternConfig {
    id: PatternId,
    enabled: bool,
    speed_mod: f32,
    accel_mod: f32,
}

impl PatternConfig {
    fn new(id: PatternId) -> Self {
        Self { id, enabled: true, speed_mod: 1.0, accel_mod: 1.0 }
    }
}

// ── Multi-ball ────────────────────────────────────────────────────────────────

struct Ball {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    target_vx: f32,
    target_vy: f32,
    is_target: bool,
}

impl Ball {
    fn new(cx: f32, cy: f32, is_target: bool, rng: &mut impl Rng) -> Self {
        let a = rng.gen::<f32>() * std::f32::consts::TAU;
        Self { x: cx, y: cy, vx: 0.0, vy: 0.0, target_vx: a.cos(), target_vy: a.sin(), is_target }
    }

    fn update(&mut self, top_s: f32, acc: f32, dt: f32, rect: Rect, radius: f32) {
        let dfx = self.target_vx * top_s - self.vx;
        let dfy = self.target_vy * top_s - self.vy;
        let dist = (dfx * dfx + dfy * dfy).sqrt();
        if dist > 1.0 {
            let step = (acc * dt).min(dist);
            self.vx += (dfx / dist) * step;
            self.vy += (dfy / dist) * step;
        }
        self.x += self.vx * dt;
        self.y += self.vy * dt;

        if self.x < rect.min.x + radius {
            self.x = rect.min.x + radius; self.vx = self.vx.abs(); self.target_vx = self.target_vx.abs();
        } else if self.x > rect.max.x - radius {
            self.x = rect.max.x - radius; self.vx = -self.vx.abs(); self.target_vx = -self.target_vx.abs();
        }
        if self.y < rect.min.y + radius {
            self.y = rect.min.y + radius; self.vy = self.vy.abs(); self.target_vy = self.target_vy.abs();
        } else if self.y > rect.max.y - radius {
            self.y = rect.max.y - radius; self.vy = -self.vy.abs(); self.target_vy = -self.target_vy.abs();
        }
    }
}

fn resolve_collisions(balls: &mut Vec<Ball>, radius: f32) {
    for i in 0..balls.len() {
        for j in (i + 1)..balls.len() {
            let (left, right) = balls.split_at_mut(j);
            let a = &mut left[i];
            let b = &mut right[0];
            let nx = b.x - a.x;
            let ny = b.y - a.y;
            let dist = (nx * nx + ny * ny).sqrt();
            let min_dist = radius * 2.0;
            if dist < min_dist && dist > 0.0 {
                let ux = nx / dist;
                let uy = ny / dist;
                let overlap = (min_dist - dist) / 2.0;
                a.x -= ux * overlap; a.y -= uy * overlap;
                b.x += ux * overlap; b.y += uy * overlap;
                let dvx = a.vx - b.vx;
                let dvy = a.vy - b.vy;
                let dot = dvx * ux + dvy * uy;
                if dot > 0.0 {
                    a.vx -= dot * ux; a.vy -= dot * uy;
                    b.vx += dot * ux; b.vy += dot * uy;
                }
            }
        }
    }
}

// ── Wide Focus peripheral digit ───────────────────────────────────────────────

struct WfDigit {
    x: f32,
    y: f32,
    ch: char,
    alpha: f32,
}

// ── Persisted settings ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize)]
struct Settings {
    speed: f32,
    accel: f32,
    timer_duration: f32,
    ball_radius: f32,
    ball_color: [u8; 3],
    bg_color: [u8; 3],
    patterns: Vec<PatternConfig>,
    current_pattern_idx: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speed: 500.0,
            accel: 10000.0,
            timer_duration: 30.0,
            ball_radius: 20.0,
            ball_color: [255, 71, 87],
            bg_color: [211, 211, 211],
            patterns: PatternId::all().iter().map(|&id| PatternConfig::new(id)).collect(),
            current_pattern_idx: 0,
        }
    }
}

// ── App ───────────────────────────────────────────────────────────────────────

struct EyeTrainer {
    speed: f32,
    accel: f32,
    timer_duration: f32,
    ball_radius: f32,
    ball_color: [u8; 3],
    bg_color: [u8; 3],
    patterns: Vec<PatternConfig>,
    current_pattern_idx: usize,

    running: bool,
    time_left: f32,
    pos: Pos2,
    dx: f32,
    dy: f32,
    angle: f32,
    vel_x: f32,
    vel_y: f32,
    dir_x: f32,
    dir_y: f32,
    rect_target_idx: usize,
    last_jump_time: f64,

    balls: Vec<Ball>,

    wf_digits: Vec<WfDigit>,
    wf_last_spawn: f64,

    canvas_rect: Rect,
    show_general_settings: bool,
    show_pattern_modal: Option<usize>,
    controls_hovered: bool,
    rng: rand::rngs::ThreadRng,
}

fn c32(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

impl EyeTrainer {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let s: Settings = cc
            .storage
            .and_then(|st| eframe::get_value(st, eframe::APP_KEY))
            .unwrap_or_default();

        let mut app = Self {
            speed: s.speed,
            accel: s.accel,
            timer_duration: s.timer_duration,
            ball_radius: s.ball_radius,
            ball_color: s.ball_color,
            bg_color: s.bg_color,
            patterns: s.patterns,
            current_pattern_idx: s.current_pattern_idx,
            running: false,
            time_left: s.timer_duration,
            pos: Pos2::new(700.0, 450.0),
            dx: 1.0, dy: 1.0,
            angle: 0.0,
            vel_x: 0.0, vel_y: 0.0,
            dir_x: 1.0, dir_y: 1.0,
            rect_target_idx: 0,
            last_jump_time: 0.0,
            balls: vec![],
            wf_digits: vec![],
            wf_last_spawn: 0.0,
            canvas_rect: Rect::EVERYTHING,
            show_general_settings: false,
            show_pattern_modal: None,
            controls_hovered: false,
            rng: rand::thread_rng(),
        };
        app.time_left = app.timer_duration;
        app
    }

    fn select_pattern(&mut self, idx: usize) {
        self.current_pattern_idx = idx;
        self.vel_x = 0.0; self.vel_y = 0.0;
        self.dir_x = 1.0; self.dir_y = 1.0;
        self.angle = 0.0;
        let rect = self.canvas_rect;
        let cx = rect.center().x;
        let cy = rect.center().y;
        let r = self.ball_radius;
        let id = self.patterns[idx].id;

        if id == PatternId::Rectangle {
            let m = r * 2.0;
            let corners = Self::rect_corners(rect, m);
            let start = self.rng.gen_range(0..4);
            self.pos = corners[start];
            loop {
                self.rect_target_idx = self.rng.gen_range(0..4);
                if self.rect_target_idx != start { break; }
            }
        } else {
            self.pos = Pos2::new(cx, cy);
        }
        if id == PatternId::Bounce {
            let a = self.rng.gen::<f32>() * std::f32::consts::TAU;
            self.dx = a.cos(); self.dy = a.sin();
        }
        if id == PatternId::WideFocus {
            self.wf_digits.clear();
            self.wf_last_spawn = 0.0;
        }
        if id == PatternId::MultiBall {
            self.init_balls(cx, cy);
        }
    }

    fn init_balls(&mut self, cx: f32, cy: f32) {
        self.balls.clear();
        self.balls.push(Ball::new(cx, cy, true, &mut self.rng));
        for _ in 0..8 {
            self.balls.push(Ball::new(cx, cy, false, &mut self.rng));
        }
    }

    fn rect_corners(rect: Rect, m: f32) -> [Pos2; 4] {
        [
            Pos2::new(rect.min.x + m, rect.min.y + m),
            Pos2::new(rect.max.x - m, rect.min.y + m),
            Pos2::new(rect.max.x - m, rect.max.y - m),
            Pos2::new(rect.min.x + m, rect.max.y - m),
        ]
    }

    fn next_scenario(&mut self) {
        let n = self.patterns.len();
        for i in 1..=n {
            let test = (self.current_pattern_idx + i) % n;
            if self.patterns[test].enabled {
                self.select_pattern(test);
                self.time_left = self.timer_duration;
                return;
            }
        }
        self.running = false;
    }

    fn update_simulation(&mut self, dt: f32, time: f64) {
        let rect = self.canvas_rect;
        let p = self.patterns[self.current_pattern_idx].clone();
        let top_s = self.speed * p.speed_mod;
        let acc = self.accel * p.accel_mod;
        let cx = rect.center().x;
        let cy = rect.center().y;
        let r = self.ball_radius;

        const SUB_STEPS: i32 = 8;
        let sub_dt = dt / SUB_STEPS as f32;

        for step in 0..SUB_STEPS {
            match p.id {
                PatternId::MultiBall => {
                    for ball in &mut self.balls {
                        ball.update(top_s, acc, sub_dt, rect, r);
                    }
                    resolve_collisions(&mut self.balls, r);
                }
                PatternId::ZigZag => {
                    let rx = (rect.width() / 2.0) - r * 3.0;
                    self.angle += (top_s * sub_dt) / rx;
                    self.pos.x = cx + self.angle.sin() * rx;
                    let bd = (self.vel_y * self.vel_y) / (2.0 * acc);
                    if self.dir_y > 0.0 && (rect.max.y - r - self.pos.y) < bd { self.dir_y = -1.0; }
                    if self.dir_y < 0.0 && (self.pos.y - rect.min.y - r) < bd { self.dir_y = 1.0; }
                    let tyv = self.dir_y * top_s;
                    let dy = tyv - self.vel_y;
                    self.vel_y += dy.signum() * (acc * sub_dt).min(dy.abs());
                    self.pos.y = (self.pos.y + self.vel_y * sub_dt).clamp(rect.min.y + r, rect.max.y - r);
                }
                PatternId::Horizontal => {
                    self.pos.y = cy;
                    let bd = (self.vel_x * self.vel_x) / (2.0 * acc);
                    if self.dir_x > 0.0 && (rect.max.x - r - self.pos.x) < bd { self.dir_x = -1.0; }
                    if self.dir_x < 0.0 && (self.pos.x - rect.min.x - r) < bd { self.dir_x = 1.0; }
                    let tvx = self.dir_x * top_s;
                    let dx = tvx - self.vel_x;
                    self.vel_x += dx.signum() * (acc * sub_dt).min(dx.abs());
                    self.pos.x = (self.pos.x + self.vel_x * sub_dt).clamp(rect.min.x + r, rect.max.x - r);
                }
                PatternId::Circular => {
                    let rad = rect.width().min(rect.height()) / 2.0 - r * 2.0;
                    let mid = self.timer_duration / 2.0;
                    let dir = if self.time_left > mid { 1.0_f32 } else { -1.0_f32 };
                    self.angle += dir * (top_s * sub_dt) / rad;
                    self.pos.x = cx + self.angle.cos() * rad;
                    self.pos.y = cy + self.angle.sin() * rad;
                }
                PatternId::FigureEight => {
                    let r8x = cx - r * 3.0;
                    let r8y = cy - r * 3.0;
                    self.angle += (top_s * sub_dt) / r8x.max(r8y);
                    self.pos.x = cx + self.angle.sin() * r8x;
                    self.pos.y = cy + (2.0 * self.angle).sin() * r8y / 2.0;
                }
                PatternId::Rectangle => {
                    let corners = Self::rect_corners(rect, r * 2.0);
                    let target = corners[self.rect_target_idx];
                    let rdx = target.x - self.pos.x;
                    let rdy = target.y - self.pos.y;
                    let rdist = (rdx * rdx + rdy * rdy).sqrt();
                    if rdist < 5.0 {
                        let old = self.rect_target_idx;
                        loop {
                            self.rect_target_idx = self.rng.gen_range(0..4);
                            if self.rect_target_idx != old { break; }
                        }
                    } else {
                        let spd = top_s * sub_dt;
                        self.pos.x += (rdx / rdist) * spd.min(rdist);
                        self.pos.y += (rdy / rdist) * spd.min(rdist);
                    }
                }
                PatternId::Jumps => {
                    // handled once per frame below
                    let _ = step;
                }
                PatternId::Bounce => {
                    let spd = top_s * sub_dt;
                    self.pos.x += self.dx * spd;
                    self.pos.y += self.dy * spd;
                    if self.pos.x < rect.min.x + r { self.pos.x = rect.min.x + r; self.dx = self.dx.abs(); }
                    if self.pos.x > rect.max.x - r { self.pos.x = rect.max.x - r; self.dx = -self.dx.abs(); }
                    if self.pos.y < rect.min.y + r { self.pos.y = rect.min.y + r; self.dy = self.dy.abs(); }
                    if self.pos.y > rect.max.y - r { self.pos.y = rect.max.y - r; self.dy = -self.dy.abs(); }
                }
                PatternId::WideFocus => {
                    let rx = (rect.width() / 2.0) - r * 3.0;
                    let wf_speed = top_s * 0.3;
                    self.angle += (wf_speed * sub_dt) / rx;
                    self.pos.x = cx + self.angle.sin() * rx;
                    let bd = (self.vel_y * self.vel_y) / (2.0 * acc);
                    if self.dir_y > 0.0 && (rect.max.y - r - self.pos.y) < bd { self.dir_y = -1.0; }
                    if self.dir_y < 0.0 && (self.pos.y - rect.min.y - r) < bd { self.dir_y = 1.0; }
                    let tyv = self.dir_y * wf_speed;
                    let dy = tyv - self.vel_y;
                    self.vel_y += dy.signum() * (acc * sub_dt).min(dy.abs());
                    self.pos.y = (self.pos.y + self.vel_y * sub_dt).clamp(rect.min.y + r, rect.max.y - r);
                }
            }
        }

        // Once-per-frame updates
        if p.id == PatternId::Jumps {
            let interval = ((3100.0 - top_s * 0.3) / 1000.0).max(0.1);
            if (time - self.last_jump_time) as f32 > interval {
                self.pos.x = rect.min.x + 100.0 + self.rng.gen::<f32>() * (rect.width() - 200.0);
                self.pos.y = rect.min.y + 100.0 + self.rng.gen::<f32>() * (rect.height() - 200.0);
                self.last_jump_time = time;
            }
        }
        if p.id == PatternId::WideFocus {
            if (time - self.wf_last_spawn) > 0.5 {
                let dist = r * 3.0 + self.rng.gen::<f32>() * r * 10.0;
                let a = self.rng.gen::<f32>() * std::f32::consts::TAU;
                let digit = self.rng.gen_range(0..10u8);
                self.wf_digits.push(WfDigit {
                    x: (self.pos.x + a.cos() * dist).clamp(rect.min.x + r * 2.0, rect.max.x - r * 2.0),
                    y: (self.pos.y + a.sin() * dist).clamp(rect.min.y + r * 2.0, rect.max.y - r * 2.0),
                    ch: char::from_digit(digit as u32, 10).unwrap(),
                    alpha: 1.0,
                });
                self.wf_last_spawn = time;
            }
            let dt_fade = dt;
            for d in &mut self.wf_digits {
                d.alpha = (d.alpha - dt_fade * 0.35).max(0.0);
            }
            self.wf_digits.retain(|d| d.alpha > 0.0);
        }

        self.time_left = (self.time_left - dt).max(0.0);
    }

    fn draw_canvas(&self, painter: &egui::Painter, rect: Rect) {
        painter.rect_filled(rect, 0.0, c32(self.bg_color));
        let ball_col = c32(self.ball_color);
        let r = self.ball_radius;
        let p = &self.patterns[self.current_pattern_idx];

        if p.id == PatternId::MultiBall {
            for ball in &self.balls {
                let col = if ball.is_target { ball_col } else { Color32::from_rgb(255, 165, 0) };
                painter.circle(Pos2::new(ball.x, ball.y), r, col, Stroke::new(3.0, Color32::WHITE));
            }
        } else {
            if p.id == PatternId::WideFocus {
                for d in &self.wf_digits {
                    let alpha = (d.alpha * 255.0) as u8;
                    let col = Color32::from_rgba_unmultiplied(
                        self.ball_color[0], self.ball_color[1], self.ball_color[2], alpha,
                    );
                    painter.text(
                        Pos2::new(d.x, d.y),
                        egui::Align2::CENTER_CENTER,
                        d.ch.to_string(),
                        egui::FontId::proportional(r * 4.0),
                        col,
                    );
                }
            }
            painter.circle(self.pos, r, ball_col, Stroke::new(3.0, Color32::WHITE));
        }
    }
}

// ── eframe App ────────────────────────────────────────────────────────────────

impl eframe::App for EyeTrainer {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        let s = Settings {
            speed: self.speed,
            accel: self.accel,
            timer_duration: self.timer_duration,
            ball_radius: self.ball_radius,
            ball_color: self.ball_color,
            bg_color: self.bg_color,
            patterns: self.patterns.clone(),
            current_pattern_idx: self.current_pattern_idx,
        };
        eframe::set_value(storage, eframe::APP_KEY, &s);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        let time = ctx.input(|i| i.time);
        let screen = ctx.screen_rect();
        self.canvas_rect = screen;

        if self.running {
            if self.time_left > 0.0 {
                self.update_simulation(dt, time);
            } else {
                self.next_scenario();
            }
            ctx.request_repaint();
        }

        // Draw canvas on background layer
        let painter = ctx.layer_painter(egui::LayerId::background());
        self.draw_canvas(&painter, screen);

        // ── Controls window ───────────────────────────────────────────────────
        let mut toggle_running = false;
        let mut select_pattern: Option<usize> = None;
        let mut open_modal: Option<usize> = None;
        let mut open_general = false;

        let opacity = if self.running && !self.controls_hovered { 0.12 } else { 1.0 };

        let resp = egui::Window::new("jEyeTrainer v0.52")
            .default_pos([10.0, 10.0])
            .resizable(false)
            .collapsible(false)
            .default_width(260.0)
            .frame(egui::Frame::window(&ctx.style()).multiply_with_opacity(opacity))
            .show(ctx, |ui| {
                ui.set_opacity(opacity);
                // Sliders
                egui::Grid::new("sliders").num_columns(2).min_col_width(80.0).show(ui, |ui| {
                    ui.label("Timer (s)");
                    let mut t = self.timer_duration as i32;
                    if ui.add(egui::Slider::new(&mut t, 15..=120).step_by(5.0)).changed() {
                        self.timer_duration = t as f32;
                        if !self.running { self.time_left = self.timer_duration; }
                    }
                    ui.end_row();

                    ui.label("Top Speed");
                    ui.add(egui::Slider::new(&mut self.speed, 50.0..=10000.0)
                        .suffix(" px/s").step_by(50.0));
                    ui.end_row();

                    let accel_on = self.patterns[self.current_pattern_idx].id.uses_accel();
                    ui.add_enabled(accel_on, egui::Label::new("Accel"));
                    ui.add_enabled(
                        accel_on,
                        egui::Slider::new(&mut self.accel, 50.0..=20000.0)
                            .suffix(" px/s²").step_by(50.0),
                    );
                    ui.end_row();
                });

                // Timer display
                let mins = (self.time_left / 60.0) as u32;
                let secs = self.time_left as u32 % 60;
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new(format!("{:02}:{:02}", mins, secs))
                            .size(26.0)
                            .color(Color32::from_rgb(214, 48, 49))
                            .strong(),
                    );
                });

                ui.separator();
                ui.label(egui::RichText::new("Scenarios").strong());

                // Pattern list
                egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                    for i in 0..self.patterns.len() {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.patterns[i].enabled, "");
                            let is_active = i == self.current_pattern_idx;
                            let label = egui::RichText::new(self.patterns[i].id.name())
                                .strong_if(is_active);
                            if ui.selectable_label(is_active, label).clicked() {
                                select_pattern = Some(i);
                            }
                            if ui.small_button("⚙").clicked() {
                                open_modal = Some(i);
                            }
                        });
                    }
                });

                ui.separator();
                if ui.button("⚙  General Settings").clicked() { open_general = true; }
                ui.separator();

                // Start / Stop button
                let (label, color) = if self.running {
                    ("■  STOP", Color32::from_rgb(214, 48, 49))
                } else {
                    ("▶  START", Color32::from_rgb(46, 213, 115))
                };
                let btn = egui::Button::new(
                    egui::RichText::new(label).strong().color(Color32::WHITE),
                )
                .fill(color)
                .min_size(egui::vec2(220.0, 36.0));
                if ui.add(btn).clicked() { toggle_running = true; }
            });

        self.controls_hovered = resp.map_or(false, |r| {
            ctx.input(|i| i.pointer.hover_pos())
                .map_or(false, |pos| r.response.rect.contains(pos))
        });
        if self.controls_hovered { ctx.request_repaint(); }

        // ── Apply UI events ───────────────────────────────────────────────────
        if toggle_running {
            self.running = !self.running;
            if self.running {
                self.time_left = self.timer_duration;
                self.select_pattern(self.current_pattern_idx);
            }
        }
        if let Some(idx) = select_pattern {
            self.select_pattern(idx);
        }
        if let Some(idx) = open_modal { self.show_pattern_modal = Some(idx); }
        if open_general { self.show_general_settings = true; }

        // ── Per-pattern settings modal ────────────────────────────────────────
        if let Some(idx) = self.show_pattern_modal {
            let mut open = true;
            egui::Window::new(self.patterns[idx].id.name())
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    egui::Grid::new("pmods").num_columns(2).show(ui, |ui| {
                        ui.label("Speed modifier");
                        ui.add(egui::Slider::new(&mut self.patterns[idx].speed_mod, 0.5..=1.5)
                            .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)));
                        ui.end_row();
                        ui.label("Accel modifier");
                        ui.add(egui::Slider::new(&mut self.patterns[idx].accel_mod, 0.5..=1.5)
                            .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)));
                        ui.end_row();
                    });
                });
            if !open { self.show_pattern_modal = None; }
        }

        // ── General settings modal ────────────────────────────────────────────
        if self.show_general_settings {
            let mut open = true;
            egui::Window::new("General Settings")
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    egui::Grid::new("gsettings").num_columns(2).show(ui, |ui| {
                        ui.label("Target size");
                        ui.add(egui::Slider::new(&mut self.ball_radius, 5.0..=50.0));
                        ui.end_row();

                        ui.label("Target color");
                        let mut col = c32(self.ball_color);
                        egui::color_picker::color_edit_button_srgba(
                            ui, &mut col, egui::color_picker::Alpha::Opaque,
                        );
                        self.ball_color = [col.r(), col.g(), col.b()];
                        ui.end_row();

                        ui.label("Background color");
                        let mut bg = c32(self.bg_color);
                        egui::color_picker::color_edit_button_srgba(
                            ui, &mut bg, egui::color_picker::Alpha::Opaque,
                        );
                        self.bg_color = [bg.r(), bg.g(), bg.b()];
                        ui.end_row();
                    });
                });
            if !open { self.show_general_settings = false; }
        }
    }
}

// ── RichText helper ───────────────────────────────────────────────────────────

trait StrongIf {
    fn strong_if(self, cond: bool) -> Self;
}
impl StrongIf for egui::RichText {
    fn strong_if(self, cond: bool) -> Self {
        if cond { self.strong() } else { self }
    }
}
