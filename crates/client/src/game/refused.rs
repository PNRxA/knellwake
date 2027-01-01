//! What is there instead of the game if the renderer is not Forward+: without Vulkan (or Direct3D 12, or Metal) Godot goes on with OpenGL,
//! where our shaders draw nonsense. Only plain controls and Godot's own font are used here.

use godot::classes::control::{LayoutPreset, SizeFlags};
use godot::classes::text_server::AutowrapMode;
use godot::classes::{
    Button, CenterContainer, ColorRect, Control, DisplayServer, IControl, Input, InputEvent,
    InputEventJoypadButton, InputEventKey, InputEventMouseButton, Label, RenderingServer,
    VBoxContainer,
};
use godot::global::{HorizontalAlignment, JoyButton, Key, MouseButton};
use godot::obj::NewAlloc;
use godot::prelude::*;

const TITLE: &str = "Knellwake can't start on this graphics card";
const WHY: &str = "It needs a graphics card and driver with Vulkan support. Updating the graphics driver often helps.";

/// Whether what is drawing can't draw the game. (Without a screen nothing is drawn, and that is fine.)
pub fn needed() -> bool {
    let method = RenderingServer::singleton().get_current_rendering_method();
    let screen = DisplayServer::singleton().get_name();
    method != "forward_plus" && screen != "headless"
}

#[derive(GodotClass)]
#[class(init, base = Control)]
pub struct KnellRefusal {
    /// A test: where its picture goes ("" = nowhere).
    pub test: Option<String>,
    /// A test: what presses Quit (pad, key or mouse).
    pub by: String,
    /// Every text and how large it is in a window 720 high.
    texts: Vec<(Gd<Control>, i32)>,
    lines: Option<Gd<VBoxContainer>>,
    size: Vector2i,
    frames: u32,
    base: Base<Control>,
}

#[godot_api]
impl IControl for KnellRefusal {
    fn ready(&mut self) {
        self.base_mut()
            .set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let mut night = ColorRect::new_alloc();
        night.set_color(Color::from_rgb(0.02, 0.02, 0.05));
        night.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let mut middle = CenterContainer::new_alloc();
        middle.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let mut lines = VBoxContainer::new_alloc();
        lines.set_alignment(godot::classes::box_container::AlignmentMode::CENTER);
        let card = RenderingServer::singleton().get_video_adapter_name();
        let card = format!("Graphics card found: {card}");
        for (text, large, light) in [(TITLE, 34, 1.0), (WHY, 20, 0.85), (&card, 16, 0.6)] {
            let mut l = Label::new_alloc();
            l.set_text(text);
            l.set_horizontal_alignment(HorizontalAlignment::CENTER);
            l.set_autowrap_mode(AutowrapMode::WORD_SMART);
            l.add_theme_color_override("font_color", Color::from_rgb(light, light, light * 0.94));
            lines.add_child(&l);
            self.texts.push((l.upcast(), large));
        }
        let mut quit = Button::new_alloc();
        quit.set_text("  Quit  ");
        quit.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        quit.connect("pressed", &self.base().callable("leave"));
        lines.add_child(&quit);
        self.texts.push((quit.clone().upcast(), 22));
        middle.add_child(&lines);
        self.base_mut().add_child(&night);
        self.base_mut().add_child(&middle);
        // (So that Enter presses it at once.)
        quit.grab_focus();
        self.lines = Some(lines);
        godot_print!("Forward+ is not available. {card}");
    }

    // (The pad is asked here: whether Godot's own list of actions has it depends on the version.)
    fn input(&mut self, e: Gd<InputEvent>) {
        if let Ok(e) = e.try_cast::<InputEventJoypadButton>()
            && e.is_pressed()
            && [JoyButton::A, JoyButton::B, JoyButton::START].contains(&e.get_button_index())
        {
            self.leave();
        }
    }

    fn process(&mut self, _dt: f64) {
        let size = DisplayServer::singleton().window_get_size();
        if size != self.size && size.y > 0 {
            self.size = size;
            let k = (size.y as f32 / 720.0).min(size.x as f32 / 1280.0);
            for (c, large) in &mut self.texts {
                let px = (*large as f32 * k).round().max(10.0) as i32;
                c.add_theme_font_size_override("font_size", px);
            }
            if let Some(l) = &mut self.lines {
                l.set_custom_minimum_size(Vector2::new(size.x as f32 * 0.8, 0.0));
                l.add_theme_constant_override("separation", (24.0 * k) as i32);
            }
        }
        if Input::singleton().is_action_just_pressed("ui_cancel") {
            self.leave();
        }
        self.tested();
    }
}

#[godot_api]
impl KnellRefusal {
    #[func]
    fn leave(&mut self) {
        if self.test.is_some() {
            godot_print!(
                "SMOKE ok: the message was there, and Quit was pressed: {}",
                self.by
            );
        }
        self.base().get_tree().quit();
    }

    /// The test: a picture, then Quit is pressed.
    fn tested(&mut self) {
        let Some(out) = &self.test else { return };
        self.frames += 1;
        match self.frames {
            10 if !out.is_empty() => {
                let path = format!("{out}/no_vulkan.png");
                let picture = self
                    .base()
                    .get_viewport()
                    .and_then(|v| v.get_texture())
                    .and_then(|t| t.get_image());
                if picture.is_none_or(|i| i.save_png(&path) != godot::global::Error::OK) {
                    godot_error!("no picture at {path}");
                }
            }
            12 | 14 => {
                let down = self.frames == 12;
                let e: Gd<InputEvent> = match self.by.as_str() {
                    "key" => {
                        let mut e = InputEventKey::new_gd();
                        e.set_keycode(Key::ENTER);
                        e.set_pressed(down);
                        e.upcast()
                    }
                    "mouse" => {
                        let Some((quit, _)) = self.texts.last() else {
                            return;
                        };
                        let at = quit.get_global_rect().center();
                        let mut e = InputEventMouseButton::new_gd();
                        e.set_button_index(MouseButton::LEFT);
                        e.set_position(at);
                        e.set_global_position(at);
                        e.set_pressed(down);
                        e.upcast()
                    }
                    _ => {
                        let mut e = InputEventJoypadButton::new_gd();
                        e.set_button_index(JoyButton::A);
                        e.set_pressed(down);
                        e.upcast()
                    }
                };
                Input::singleton().parse_input_event(&e);
            }
            60 => {
                godot_print!("SMOKE FAILED: Quit does not answer: {}", self.by);
                self.base().get_tree().quit_ex().exit_code(1).done();
            }
            _ => {}
        }
    }
}
