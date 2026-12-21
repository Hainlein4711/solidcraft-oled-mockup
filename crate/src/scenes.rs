use crate::font::{Canvas, HEIGHT, WIDTH};
use crate::loader::CustomContent;

#[derive(Debug, Clone)]
pub struct ScreenState {
    pub scene: usize,
    pub menu_index: usize,
    pub menu_flags: [bool; 3],
    pub paused: bool,
    pub custom: Option<CustomContent>,
    pub load_error: Option<String>,
}

impl ScreenState {
    pub fn new() -> Self {
        Self {
            scene: 0,
            menu_index: 0,
            menu_flags: [true, false, true],
            paused: false,
            custom: None,
            load_error: None,
        }
    }

    pub fn scene_count(&self) -> usize {
        if self.custom.is_some() { 5 } else { 4 }
    }

    pub fn next_scene(&mut self) {
        self.scene = (self.scene + 1) % self.scene_count();
    }

    pub fn prev_scene(&mut self) {
        let count = self.scene_count();
        self.scene = (self.scene + count - 1) % count;
    }

    pub fn on_key_down(&mut self, code: &str) {
        match code {
            "ArrowRight" => self.next_scene(),
            "ArrowLeft" => self.prev_scene(),
            "Space" => self.paused = !self.paused,
            "KeyR" => {
                self.scene = 0;
                self.menu_index = 0;
                self.paused = false;
            }
            "ArrowUp" if self.scene == 3 => {
                self.menu_index = (self.menu_index + 2) % 3;
            }
            "ArrowDown" if self.scene == 3 => {
                self.menu_index = (self.menu_index + 1) % 3;
            }
            "Enter" if self.scene == 3 => {
                self.menu_flags[self.menu_index] = !self.menu_flags[self.menu_index];
            }
            _ => {}
        }
    }

    pub fn on_pointer_down(&mut self, button: u8) {
        if button == 0 {
            if self.scene == 3 {
                self.menu_flags[self.menu_index] = !self.menu_flags[self.menu_index];
            } else {
                self.next_scene();
            }
        } else if button == 1 {
            self.next_scene();
        }
    }

    pub fn render(&self, now_ms: u64) -> Vec<u8> {
        let mut c = Canvas::new();
        if let Some(err) = &self.load_error {
            c.draw_text(2, 3, "FILE ERROR", 1);
            c.draw_hline(0, 14, WIDTH as i32);
            c.draw_text(2, 22, err, 1);
            return c.rgba;
        }
        match self.scene {
            0 => render_smarthome(&mut c, now_ms),
            1 => render_printer(&mut c, now_ms),
            2 => render_simrig(&mut c, now_ms),
            3 => render_menu(&mut c, self),
            _ => render_custom(&mut c, self.custom.as_ref()),
        }
        c.rgba
    }
}

fn render_smarthome(c: &mut Canvas, now_ms: u64) {
    let t = (now_ms as f32) * 0.001;
    c.draw_text(2, 3, "HOME NODE  18:42", 1);
    // WiFi signal bars in top-right (yellow zone)
    for b in 0..4 {
        let h = (b + 1) * 2;
        c.fill_rect(108 + b * 4, 11 - h, 2, h, true);
    }
    c.draw_hline(0, 14, WIDTH as i32);

    let temp = 21.8 + 0.4 * (t * 0.5).sin();
    let hum = 46 + ((t * 0.3).sin() * 2.0).round() as i32;
    let watts = 142 + ((t * 1.4).sin() * 18.0).round() as i32;

    c.draw_text(4, 20, &format!("{temp:.1} C"), 2);
    c.draw_text(4, 42, &format!("RH {hum}%"), 1);
    c.draw_text(64, 42, &format!("{watts} W"), 1);
    c.draw_progress_bar(4, 53, 120, 8, (watts as f32 / 300.0).clamp(0.1, 1.0));
}

fn render_printer(c: &mut Canvas, now_ms: u64) {
    let t = (now_ms as f32) * 0.001;
    let pct = ((t * 0.06) % 1.0).clamp(0.0, 1.0);
    c.draw_text(2, 3, &format!("KLIPPER  {:>3}%", (pct * 100.0) as i32), 1);
    c.draw_hline(0, 14, WIDTH as i32);

    let noz = 215 + ((t * 1.8).sin() * 1.5).round() as i32;
    let bed = 60 + ((t * 0.8).cos() * 1.0).round() as i32;
    c.draw_text(4, 19, &format!("NOZ {noz}/215C"), 1);
    c.draw_text(4, 30, &format!("BED  {bed}/60C"), 1);
    let z = 1.2 + pct * 42.0;
    c.draw_text(82, 19, &format!("Z {z:4.1}"), 1);
    c.draw_text(82, 30, "FAN 85%", 1);
    c.draw_progress_bar(4, 45, 120, 12, pct);
}

fn render_simrig(c: &mut Canvas, now_ms: u64) {
    let t = (now_ms as f32) * 0.001;
    let rpm_frac = (0.35 + 0.62 * (0.5 + 0.5 * (t * 2.2).sin())).clamp(0.0, 1.0);
    // Top 16px RPM shift bar (yellow zone on dual-color OLED!)
    c.draw_progress_bar(2, 2, 124, 10, rpm_frac);
    c.draw_hline(0, 14, WIDTH as i32);

    let gear = ((rpm_frac * 5.0).floor() as i32 + 1).clamp(1, 6);
    c.draw_rect(4, 18, 28, 42);
    c.draw_text(13, 32, &format!("{gear}"), 2);

    let speed = (gear * 38) + (rpm_frac * 24.0) as i32;
    c.draw_text(40, 20, &format!("{speed:>3} KPH"), 2);
    c.draw_text(40, 40, "LAP 1:24.38", 1);
    c.draw_text(40, 51, "BIAS 56.5%", 1);
}

fn render_menu(c: &mut Canvas, state: &ScreenState) {
    c.draw_text(2, 3, "ENCODER MENU", 1);
    c.draw_hline(0, 14, WIDTH as i32);
    let items = ["RELAY 1", "FAN PWM", "OLED DIM"];
    for (idx, label) in items.iter().enumerate() {
        let y = 20 + idx as i32 * 14;
        let prefix = if idx == state.menu_index { ">" } else { " " };
        let val = if state.menu_flags[idx] { "ON" } else { "OFF" };
        c.draw_text(4, y, &format!("{prefix} {label:<9} [{val}]"), 1);
    }
}

fn render_custom(c: &mut Canvas, custom: Option<&CustomContent>) {
    let Some(content) = custom else {
        c.draw_text(8, 28, "NO FILE LOADED", 1);
        return;
    };
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let on = content.pixels.get(y * WIDTH + x).copied().unwrap_or(false);
            c.set_pixel(x as i32, y as i32, on);
        }
    }
}
