use macroquad::prelude::*;
use std::f32::consts::PI;

/// Quaternion structure: q = a + bi + cj + dk
/// where a, b, c, d are real numbers and i, j, k are quaternion imaginary units
#[derive(Debug, Clone, Copy)]
struct Quaternion {
    a: f32, // real part (scalar)
    b: f32, // i component
    c: f32, // j component  
    d: f32, // k component
}

impl Quaternion {
    fn new(a: f32, b: f32, c: f32, d: f32) -> Self {
        Quaternion { a, b, c, d }
    }

    #[allow(dead_code)]
    fn from_vec4(v: Vec4) -> Self {
        Quaternion { a: v.x, b: v.y, c: v.z, d: v.w }
    }

    #[allow(dead_code)]
    fn to_vec4(&self) -> Vec4 {
        vec4(self.a, self.b, self.c, self.d)
    }

    fn magnitude(&self) -> f32 {
        (self.a * self.a + self.b * self.b + self.c * self.c + self.d * self.d).sqrt()
    }

    fn normalize(&self) -> Self {
        let mag = self.magnitude();
        if mag > 0.0 {
            Quaternion {
                a: self.a / mag,
                b: self.b / mag,
                c: self.c / mag,
                d: self.d / mag,
            }
        } else {
            *self
        }
    }

    /// Quaternion multiplication
    fn mul(&self, other: &Quaternion) -> Self {
        Quaternion {
            a: self.a * other.a - self.b * other.b - self.c * other.c - self.d * other.d,
            b: self.a * other.b + self.b * other.a + self.c * other.d - self.d * other.c,
            c: self.a * other.c - self.b * other.d + self.c * other.a + self.d * other.b,
            d: self.a * other.d + self.b * other.c - self.c * other.b + self.d * other.a,
        }
    }

    /// Rotate a 3D vector using this quaternion (must be normalized)
    fn rotate_vector(&self, v: Vec3) -> Vec3 {
        let q_vec = Quaternion::new(0.0, v.x, v.y, v.z);
        let q_conj = Quaternion::new(self.a, -self.b, -self.c, -self.d);
        let result = self.mul(&q_vec).mul(&q_conj);
        vec3(result.b, result.c, result.d)
    }

    fn to_rotation_matrix(&self) -> Mat4 {
        let q = self.normalize();
        let xx = q.b * q.b;
        let yy = q.c * q.c;
        let zz = q.d * q.d;
        let xy = q.b * q.c;
        let xz = q.b * q.d;
        let yz = q.c * q.d;
        let wx = q.a * q.b;
        let wy = q.a * q.c;
        let wz = q.a * q.d;

        Mat4::from_cols(
            vec4(1.0 - 2.0 * (yy + zz), 2.0 * (xy + wz), 2.0 * (xz - wy), 0.0),
            vec4(2.0 * (xy - wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz + wx), 0.0),
            vec4(2.0 * (xz + wy), 2.0 * (yz - wx), 1.0 - 2.0 * (xx + yy), 0.0),
            vec4(0.0, 0.0, 0.0, 1.0),
        )
    }
}

struct AppState {
    // 7 parameters
    a: f32, // real part
    b: f32, // i coefficient
    c: f32, // j coefficient
    d: f32, // k coefficient
    i: f32, // quaternion i parameter (used for rotation axis/angle)
    j: f32, // quaternion j parameter
    k: f32, // quaternion k parameter
    
    camera_distance: f32,
    camera_angle_x: f32,
    camera_angle_y: f32,
    auto_rotate: bool,
    show_axes: bool,
    show_trail: bool,
    trail: Vec<Vec3>,
    time: f32,
}

impl AppState {
    fn new() -> Self {
        AppState {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 0.0,
            i: 0.0,
            j: 1.0,
            k: 0.0,
            camera_distance: 8.0,
            camera_angle_x: 0.5,
            camera_angle_y: 0.0,
            auto_rotate: true,
            show_axes: true,
            show_trail: true,
            trail: Vec::new(),
            time: 0.0,
        }
    }

    fn get_quaternion(&self) -> Quaternion {
        Quaternion::new(self.a, self.b, self.c, self.d)
    }

    fn get_rotation_quaternion(&self) -> Quaternion {
        // Create a rotation quaternion from i, j, k parameters
        let angle = self.i * PI;
        let axis = vec3(self.j, self.k, (1.0 - self.j * self.j - self.k * self.k).max(0.0).sqrt()).normalize();
        Quaternion::new(
            (angle / 2.0).cos(),
            axis.x * (angle / 2.0).sin(),
            axis.y * (angle / 2.0).sin(),
            axis.z * (angle / 2.0).sin(),
        )
    }
}

fn draw_text_shadow(text: &str, x: f32, y: f32, font_size: f32, color: Color) {
    draw_text(text, x + 1.0, y + 1.0, font_size, Color::new(0.0, 0.0, 0.0, 0.7));
    draw_text(text, x, y, font_size, color);
}

fn draw_slider(label: &str, value: &mut f32, min: f32, max: f32, x: f32, y: f32, width: f32) -> bool {
    let mut changed = false;
    
    draw_text_shadow(label, x, y - 2.0, 14.0, WHITE);
    
    // Slider background
    draw_rectangle(x, y + 12.0, width, 8.0, Color::new(0.2, 0.2, 0.2, 0.8));
    
    // Slider fill
    let t = (*value - min) / (max - min);
    draw_rectangle(x, y + 12.0, width * t.clamp(0.0, 1.0), 8.0, Color::new(0.3, 0.6, 0.9, 0.8));
    
    // Slider handle
    let handle_x = x + width * t.clamp(0.0, 1.0);
    draw_circle(handle_x, y + 16.0, 8.0, Color::new(0.5, 0.8, 1.0, 1.0));
    
    // Value text
    draw_text_shadow(&format!("{:.2}", *value), x + width + 8.0, y + 18.0, 14.0, YELLOW);
    
    // Check for mouse interaction
    let mouse_pos = mouse_position();
    let slider_rect = Rect::new(x - 5.0, y + 8.0, width + 10.0, 16.0);
    
    if is_mouse_button_down(MouseButton::Left) && slider_rect.contains(mouse_pos.into()) {
        let new_t = ((mouse_pos.0 - x) / width).clamp(0.0, 1.0);
        *value = min + new_t * (max - min);
        changed = true;
    }
    
    changed
}

fn draw_button(label: &str, x: f32, y: f32, width: f32, height: f32, active: bool) -> bool {
    let mouse_pos = mouse_position();
    let rect = Rect::new(x, y, width, height);
    let hovered = rect.contains(mouse_pos.into());
    
    let bg_color = if active {
        Color::new(0.2, 0.7, 0.3, 0.9)
    } else if hovered {
        Color::new(0.3, 0.3, 0.3, 0.9)
    } else {
        Color::new(0.2, 0.2, 0.2, 0.8)
    };
    
    draw_rectangle(x, y, width, height, bg_color);
    draw_rectangle_lines(x, y, width, height, 1.0, Color::new(0.5, 0.5, 0.5, 0.5));
    
    let text_width = measure_text(label, None, 16, 1.0).width;
    draw_text(
        label,
        x + (width - text_width) / 2.0,
        y + height / 2.0 + 5.0,
        16.0,
        WHITE,
    );
    
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn draw_3d_axes(show_axes: bool) {
    if !show_axes { return; }

    let axis_length = 3.0;

    // X axis - Red
    draw_line_3d(vec3(0.0, 0.0, 0.0), vec3(axis_length, 0.0, 0.0), RED);

    // Y axis - Green
    draw_line_3d(vec3(0.0, 0.0, 0.0), vec3(0.0, axis_length, 0.0), GREEN);

    // Z axis - Blue
    draw_line_3d(vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, axis_length), BLUE);

    // Axis labels
    draw_text("X", screen_width() / 2.0 + 100.0, screen_height() / 2.0 - 80.0, 20.0, RED);
    draw_text("Y", screen_width() / 2.0 + 80.0, screen_height() / 2.0 - 100.0, 20.0, GREEN);
    draw_text("Z", screen_width() / 2.0 + 90.0, screen_height() / 2.0 - 90.0, 20.0, BLUE);
}

fn draw_arrow(start: Vec3, end: Vec3, color: Color) {
    draw_line_3d(start, end, color);

    // Draw small arrowhead (sphere at tip)
    draw_sphere(end, 0.06, None, color);
}

fn draw_rotated_cube(q: &Quaternion, time: f32) {
    let _rotation = q.to_rotation_matrix();
    
    // Create a cube with vertices
    let size = 1.0;
    let vertices = [
        vec3(-size, -size, -size),
        vec3(size, -size, -size),
        vec3(size, size, -size),
        vec3(-size, size, -size),
        vec3(-size, -size, size),
        vec3(size, -size, size),
        vec3(size, size, size),
        vec3(-size, size, size),
    ];
    
    // Rotate vertices
    let mut rotated_vertices = [Vec3::ZERO; 8];
    for (i, &v) in vertices.iter().enumerate() {
        let rotated = q.rotate_vector(v);
        rotated_vertices[i] = rotated;
    }
    
    // Cube edges
    let edges = [
        (0, 1), (1, 2), (2, 3), (3, 0), // Bottom face
        (4, 5), (5, 6), (6, 7), (7, 4), // Top face
        (0, 4), (1, 5), (2, 6), (3, 7), // Connecting edges
    ];
    
    // Draw edges
    for &(i, j) in &edges {
        let color = Color::new(
            0.5 + 0.5 * (time + i as f32 * 0.5).sin(),
            0.5 + 0.5 * (time + j as f32 * 0.3).cos(),
            0.8,
            1.0,
        );
        draw_line_3d(rotated_vertices[i], rotated_vertices[j], color);
    }
    
    // Draw vertices as small spheres
    for (i, &v) in rotated_vertices.iter().enumerate() {
        let color = match i {
            0 => RED,
            1 => GREEN,
            2 => BLUE,
            3 => YELLOW,
            4 => MAGENTA,
            5 => Color::new(0.0, 1.0, 1.0, 1.0),
            6 => Color::new(1.0, 0.65, 0.0, 1.0),
            _ => WHITE,
        };
        draw_sphere(v, 0.08, None, color);
    }
}

fn draw_trail(trail: &Vec<Vec3>) {
    if trail.len() < 2 { return; }
    
    for i in 1..trail.len() {
        let t = i as f32 / trail.len() as f32;
        let color = Color::new(
            1.0 - t * 0.5,
            0.5 + t * 0.5,
            1.0 - t,
            t * 0.8,
        );
        draw_line_3d(trail[i - 1], trail[i], color);
    }
}

fn draw_info_panel(state: &AppState, x: f32, y: f32) {
    let panel_width = 280.0;
    let panel_height = 200.0;
    
    // Panel background
    draw_rectangle(x, y, panel_width, panel_height, Color::new(0.1, 0.1, 0.15, 0.85));
    draw_rectangle_lines(x, y, panel_width, panel_height, 1.0, Color::new(0.3, 0.3, 0.4, 0.5));
    
    let q = state.get_quaternion();
    let _rot_q = state.get_rotation_quaternion();
    
    draw_text_shadow("Quaternion Info", x + 10.0, y + 20.0, 18.0, Color::new(0.5, 0.8, 1.0, 1.0));
    
    let info_text = format!(
        "q = {:.2} + {:.2}i + {:.2}j + {:.2}k\n\
         |q| = {:.3}\n\
         Rotation: {:.2} rad\n\
         Axis: ({:.2}, {:.2}, {:.2})\n\
         Trail points: {}",
        q.a, q.b, q.c, q.d,
        q.magnitude(),
        state.i * PI,
        state.j, state.k, 
        (1.0 - state.j * state.j - state.k * state.k).max(0.0).sqrt(),
        state.trail.len()
    );
    
    let lines: Vec<&str> = info_text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        draw_text_shadow(line, x + 10.0, y + 45.0 + i as f32 * 18.0, 14.0, WHITE);
    }
}

#[macroquad::main("Quaternion 3D Visualizer")]
async fn main() {
    let mut state = AppState::new();
    
    // Set up initial camera
    let mut camera = Camera3D {
        position: vec3(0.0, 0.0, state.camera_distance),
        up: vec3(0.0, 1.0, 0.0),
        target: vec3(0.0, 0.0, 0.0),
        ..Default::default()
    };
    
    loop {
        let dt = get_frame_time();
        state.time += dt;
        
        // Auto-rotate camera
        if state.auto_rotate {
            state.camera_angle_y += dt * 0.3;
        }
        
        // Update camera position
        camera.position = vec3(
            state.camera_distance * state.camera_angle_x.cos() * state.camera_angle_y.sin(),
            state.camera_distance * state.camera_angle_x.sin(),
            state.camera_distance * state.camera_angle_x.cos() * state.camera_angle_y.cos(),
        );
        
        // Handle mouse drag for camera rotation
        if is_mouse_button_down(MouseButton::Right) {
            let mouse_delta = mouse_delta_position();
            state.camera_angle_y += mouse_delta.x * 2.0;
            state.camera_angle_x += mouse_delta.y * 2.0;
            state.camera_angle_x = state.camera_angle_x.clamp(-PI / 2.0 + 0.1, PI / 2.0 - 0.1);
        }
        
        // Handle scroll for zoom
        let (_, scroll_y) = mouse_wheel();
        state.camera_distance -= scroll_y * 0.5;
        state.camera_distance = state.camera_distance.clamp(2.0, 20.0);
        
        // Update trail
        let q = state.get_quaternion();
        let _rot_q = state.get_rotation_quaternion();
        let rotated_pos = _rot_q.rotate_vector(vec3(1.0, 1.0, 1.0));
        
        if state.show_trail {
            state.trail.push(rotated_pos);
            if state.trail.len() > 200 {
                state.trail.remove(0);
            }
        }
        
        // Clear screen
        clear_background(Color::new(0.05, 0.05, 0.08, 1.0));
        
        // Set camera and draw 3D scene
        set_camera(&camera);
        
        // Draw grid
        draw_grid(20, 1.0, Color::new(0.2, 0.2, 0.25, 0.3), Color::new(0.15, 0.15, 0.2, 0.2));
        
        // Draw axes
        draw_3d_axes(state.show_axes);
        
        // Draw rotated cube
        draw_rotated_cube(&_rot_q, state.time);
        
        // Draw trail
        draw_trail(&state.trail);
        
        // Draw quaternion visualization arrow
        let q_vec = vec3(q.b, q.c, q.d);
        if q_vec.length() > 0.01 {
            draw_arrow(vec3(0.0, 0.0, 0.0), q_vec.normalize() * 2.0, Color::new(1.0, 0.5, 0.0, 0.8));
        }
        
        set_default_camera();
        
        // UI Panel background
        let ui_x = 10.0;
        let ui_y = 10.0;
        let ui_width = 320.0;
        let ui_height = 520.0;
        
        draw_rectangle(ui_x, ui_y, ui_width, ui_height, Color::new(0.08, 0.08, 0.12, 0.9));
        draw_rectangle_lines(ui_x, ui_y, ui_width, ui_height, 1.0, Color::new(0.3, 0.3, 0.4, 0.5));
        
        // Title
        draw_text_shadow("Quaternion 3D Visualizer", ui_x + 10.0, ui_y + 25.0, 20.0, Color::new(0.5, 0.8, 1.0, 1.0));
        draw_text_shadow("Parameters (a, b, c, d, i, j, k)", ui_x + 10.0, ui_y + 45.0, 14.0, Color::new(0.7, 0.7, 0.7, 1.0));
        
        // Parameter sliders
        let mut _changed = false;
        let slider_y_start = ui_y + 65.0;
        let slider_spacing = 55.0;
        
        _changed |= draw_slider("a (real)", &mut state.a, -2.0, 2.0, ui_x + 10.0, slider_y_start, 200.0);
        _changed |= draw_slider("b (i)", &mut state.b, -2.0, 2.0, ui_x + 10.0, slider_y_start + slider_spacing, 200.0);
        _changed |= draw_slider("c (j)", &mut state.c, -2.0, 2.0, ui_x + 10.0, slider_y_start + slider_spacing * 2.0, 200.0);
        _changed |= draw_slider("d (k)", &mut state.d, -2.0, 2.0, ui_x + 10.0, slider_y_start + slider_spacing * 3.0, 200.0);
        _changed |= draw_slider("i (rotation angle)", &mut state.i, -1.0, 1.0, ui_x + 10.0, slider_y_start + slider_spacing * 4.0, 200.0);
        _changed |= draw_slider("j (axis y)", &mut state.j, -1.0, 1.0, ui_x + 10.0, slider_y_start + slider_spacing * 5.0, 200.0);
        _changed |= draw_slider("k (axis z)", &mut state.k, -1.0, 1.0, ui_x + 10.0, slider_y_start + slider_spacing * 6.0, 200.0);
        
        // Buttons
        let button_y = slider_y_start + slider_spacing * 7.0 + 10.0;
        if draw_button("Reset", ui_x + 10.0, button_y, 70.0, 28.0, false) {
            state = AppState::new();
        }
        
        if draw_button("Auto Rotate", ui_x + 90.0, button_y, 100.0, 28.0, state.auto_rotate) {
            state.auto_rotate = !state.auto_rotate;
        }
        
        if draw_button("Axes", ui_x + 200.0, button_y, 60.0, 28.0, state.show_axes) {
            state.show_axes = !state.show_axes;
        }
        
        if draw_button("Trail", ui_x + 10.0, button_y + 35.0, 70.0, 28.0, state.show_trail) {
            state.show_trail = !state.show_trail;
            if !state.show_trail {
                state.trail.clear();
            }
        }
        
        if draw_button("Clear Trail", ui_x + 90.0, button_y + 35.0, 100.0, 28.0, false) {
            state.trail.clear();
        }
        
        // Preset buttons
        let preset_y = button_y + 75.0;
        draw_text_shadow("Presets:", ui_x + 10.0, preset_y, 14.0, Color::new(0.7, 0.7, 0.7, 1.0));
        
        if draw_button("Identity", ui_x + 10.0, preset_y + 15.0, 70.0, 24.0, false) {
            state.a = 1.0; state.b = 0.0; state.c = 0.0; state.d = 0.0;
            state.i = 0.0; state.j = 0.0; state.k = 1.0;
        }
        
        if draw_button("90° X", ui_x + 90.0, preset_y + 15.0, 60.0, 24.0, false) {
            state.a = 0.707; state.b = 0.707; state.c = 0.0; state.d = 0.0;
            state.i = 0.5; state.j = 1.0; state.k = 0.0;
        }
        
        if draw_button("90° Y", ui_x + 160.0, preset_y + 15.0, 60.0, 24.0, false) {
            state.a = 0.707; state.b = 0.0; state.c = 0.707; state.d = 0.0;
            state.i = 0.5; state.j = 0.0; state.k = 1.0;
        }
        
        if draw_button("90° Z", ui_x + 230.0, preset_y + 15.0, 60.0, 24.0, false) {
            state.a = 0.707; state.b = 0.0; state.c = 0.0; state.d = 0.707;
            state.i = 0.5; state.j = 0.0; state.k = 0.0;
        }
        
        // Info panel
        draw_info_panel(&state, screen_width() - 300.0, 10.0);
        
        // Instructions
        let inst_y = screen_height() - 80.0;
        draw_rectangle(10.0, inst_y, 400.0, 70.0, Color::new(0.08, 0.08, 0.12, 0.85));
        draw_text_shadow("Controls:", 20.0, inst_y + 18.0, 16.0, Color::new(0.5, 0.8, 1.0, 1.0));
        draw_text_shadow("Right-click drag: Rotate camera", 20.0, inst_y + 35.0, 14.0, WHITE);
        draw_text_shadow("Scroll: Zoom in/out", 20.0, inst_y + 52.0, 14.0, WHITE);
        draw_text_shadow("Sliders: Adjust 7 quaternion parameters", 20.0, inst_y + 69.0, 14.0, WHITE);
        
        next_frame().await;
    }
}

