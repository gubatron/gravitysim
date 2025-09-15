use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::Color;
use sdl2::rect::Point;
use std::time::Duration;

const WINDOW_WIDTH: f64 = 1600.0; // Window width constant
const WINDOW_HEIGHT: f64 = 900.0; // Window height constant
const G: f64 = 0.00005; // Reduced gravitational constant
const DT: f64 = 0.001; // Time step for stability
const SOFTENING: f64 = 150.0; // Increased to reduce close-encounter forces
const MAX_VELOCITY: f64 = 5000.0; // Cap velocity magnitude

/// Represents a body with mass, position, velocity, radius, and density.
#[derive(Debug, Clone, Copy)]
pub struct MassBody {
    pub mass: f64,
    pub position: [f64; 3],
    pub velocity: [f64; 3],
    pub radius: f64,
    /// Density of the body: 1.0 = fully saturated solid atoms, 0.0 = empty.
    pub density: f64,
}

impl MassBody {
    pub fn color(&self, index: usize) -> Color {
        // A simple hue-cycling palette
        let hue = (index as f32 * 30.0) % 360.0;
        let (r, g, b) = hsl_to_rgb(hue, 0.8, 0.6);
        // Map density (0.0 to 1.0) to alpha (0 to 255)
        let alpha = (self.density.clamp(0.0, 1.0) * 255.0).round() as u8;
        Color::RGBA(r, g, b, alpha)
    }
}

/// Vector helper functions
fn vec3_sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn vec3_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn vec3_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn vec3_norm(a: [f64; 3]) -> f64 {
    vec3_dot(a, a).sqrt()
}

fn vec3_normalize(mut a: [f64; 3]) -> [f64; 3] {
    let norm = vec3_norm(a);
    if norm > 0.0 {
        a[0] /= norm;
        a[1] /= norm;
        a[2] /= norm;
    }
    a
}

fn physics_step(bodies: &mut [MassBody]) {
    // 1️⃣ Allocate force accumulator
    let mut forces: Vec<[f64; 3]> = vec![[0.0, 0.0, 0.0]; bodies.len()];
    // 2️⃣ Compute pairwise forces (Newton’s 3rd law)
    for i in 0..bodies.len() {
        for j in (i + 1)..bodies.len() {
            let dx = bodies[j].position[0] - bodies[i].position[0];
            let dy = bodies[j].position[1] - bodies[i].position[1];
            let dz = bodies[j].position[2] - bodies[i].position[2];
            let dist_sq = dx * dx + dy * dy + dz * dz + SOFTENING;
            let dist = dist_sq.sqrt();
            // Magnitude of the force
            let force_mag = G * bodies[i].mass * bodies[j].mass / dist_sq;
            // Direction (unit vector from i to j)
            let fx = force_mag * dx / dist;
            let fy = force_mag * dy / dist;
            let fz = force_mag * dz / dist;
            // Apply to the accumulator (i gets +, j gets -)
            forces[i][0] += fx;
            forces[i][1] += fy;
            forces[i][2] += fz;
            forces[j][0] -= fx;
            forces[j][1] -= fy;
            forces[j][2] -= fz;
        }
    }
    // 3️⃣ Update velocity and position using explicit Euler
    for (body, force) in bodies.iter_mut().zip(forces) {
        // Acceleration = F / m
        let ax = force[0] / body.mass;
        let ay = force[1] / body.mass;
        let az = force[2] / body.mass;
        // Update velocity
        body.velocity[0] += ax * DT;
        body.velocity[1] += ay * DT;
        body.velocity[2] += az * DT;
        // Cap velocity magnitude
        let vel_magnitude = (body.velocity[0].powi(2) + body.velocity[1].powi(2) + body.velocity[2].powi(2)).sqrt();
        if vel_magnitude > MAX_VELOCITY {
            let scale = MAX_VELOCITY / vel_magnitude;
            body.velocity[0] *= scale;
            body.velocity[1] *= scale;
            body.velocity[2] *= scale;
        }
        // Update position
        body.position[0] += body.velocity[0] * DT;
        body.position[1] += body.velocity[1] * DT;
        body.position[2] += body.velocity[2] * DT;
        // No clamping in 3D
    }
}

/// Very small helper: HSL → RGB (0-255)
fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let h_prime = h / 60.0;
    let x = c * (1.0 - ((h_prime % 2.0) - 1.0).abs());
    let (r1, g1, b1) = match h_prime as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        5 | 6 => (c, 0.0, x),
        _ => (0.0, 0.0, 0.0),
    };
    let m = l - c / 2.0;
    (
        ((r1 + m) * 255.0).round() as u8,
        ((g1 + m) * 255.0).round() as u8,
        ((b1 + m) * 255.0).round() as u8,
    )
}

/// Draw a solid circle by drawing a series of vertical lines
fn draw_filled_circle(
    canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
    centre: (i32, i32),
    radius: i32,
    colour: sdl2::pixels::Color,
) {
    if radius <= 0 {
        return;
    }
    canvas.set_draw_color(colour);
    for dx in 0..=radius {
        let dy = ((radius * radius - dx * dx) as f64).sqrt() as i32;
        let x1 = centre.0.checked_sub(dx).unwrap_or(i32::MIN);
        let x2 = centre.0.checked_add(dx).unwrap_or(i32::MAX);
        let y1 = centre.1.checked_sub(dy).unwrap_or(i32::MIN);
        let y2 = centre.1.checked_add(dy).unwrap_or(i32::MAX);
        // Draw lines if they are at least partially within the window
        if x1 >= 0 && x1 < WINDOW_WIDTH as i32 {
            canvas
                .draw_line(
                    Point::new(x1, y1.max(0).min(WINDOW_HEIGHT as i32)),
                    Point::new(x1, y2.max(0).min(WINDOW_HEIGHT as i32)),
                )
                .unwrap();
        }
        if x2 >= 0 && x2 < WINDOW_WIDTH as i32 {
            canvas
                .draw_line(
                    Point::new(x2, y1.max(0).min(WINDOW_HEIGHT as i32)),
                    Point::new(x2, y2.max(0).min(WINDOW_HEIGHT as i32)),
                )
                .unwrap();
        }
    }
}

fn main() -> Result<(), String> {
    /* ------------------------------------------------------------------
     * 1️⃣ SDL2 bootstrap
     * ------------------------------------------------------------------ */
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;
    let window = video_subsystem
        .window("GravitySim", WINDOW_WIDTH as u32, WINDOW_HEIGHT as u32)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;
    let mut canvas = window
        .into_canvas()
        .present_vsync() // Vsync = cap frame-rate
        .build()
        .map_err(|e| e.to_string())?;

    /* ------------------------------------------------------------------
     * 2️⃣ Create bodies
     * ------------------------------------------------------------------ */
    let mut bodies = Vec::with_capacity(9); // Sun + 8 planets
    // Sun – centre of the window
    bodies.push(MassBody {
        mass: 1.0e12, // Reduced to weaken gravitational pull
        position: [WINDOW_WIDTH / 2.0, WINDOW_HEIGHT / 2.0, 0.0], // (800, 450, 0)
        velocity: [0.0, 0.0, 0.0],
        radius: 20.0, // Scaled sun radius
        density: 1.41 / 5.51, // Normalized density (sun: 1.41 g/cm³)
    });
    // Planets: Mercury, Venus, Earth, Mars, Jupiter, Saturn, Uranus, Neptune
    let planet_data = [
        // (distance in AU, mass relative to Earth, radius in pixels, density in g/cm³, orbital speed in km/s)
        (0.39, 0.055, 5.0, 5.43, 47.9), // Mercury
        (0.72, 0.815, 6.5, 5.24, 35.0), // Venus
        (1.00, 1.000, 7.0, 5.51, 29.8), // Earth
        (1.52, 0.107, 5.5, 3.93, 24.1), // Mars
        (5.20, 317.8, 15.0, 1.33, 13.1), // Jupiter
        (9.58, 95.2, 12.0, 0.69, 9.7), // Saturn
        (19.18, 14.5, 9.0, 1.27, 6.8), // Uranus
        (30.07, 17.1, 9.0, 1.64, 5.4), // Neptune
    ];
    let au_to_pixels = 1400.0 / 30.07; // Scale 30.07 AU to 1400 pixels
    let earth_mass = 1.0e8; // Base mass for Earth
    let pixel_per_meter = au_to_pixels / 1.496e11; // Pixels per meter (1 AU = 1.496e11 meters)
    let velocity_scale = 1000.0; // Significantly increased for sufficient orbital speed
    // Log initial state with calculated velocity
    println!("Initial state:");
    for (i, &(au_distance, mass_ratio, radius, density, orbital_speed)) in planet_data.iter().enumerate() {
        let distance = au_distance * au_to_pixels;
        let x = WINDOW_WIDTH / 2.0 + distance;
        let y = WINDOW_HEIGHT / 2.0;
        let velocity = orbital_speed * 1e3 * pixel_per_meter * velocity_scale;
        println!(
            "Body {}: pos=({:.2}, {:.2}, 0.00), vel=(0.00, {:.6}, 0.00), dist={:.2}",
            i + 1, x, y, velocity, distance
        );
    }
    for (i, &(au_distance, mass_ratio, radius, density, orbital_speed)) in planet_data.iter().enumerate() {
        let distance = au_distance * au_to_pixels; // Convert AU to pixels
        let x = WINDOW_WIDTH / 2.0 + distance; // Place along x-axis from sun
        let y = WINDOW_HEIGHT / 2.0; // Center vertically
        let velocity = orbital_speed * 1e3 * pixel_per_meter * velocity_scale; // Convert km/s to pixels/s
        println!("Assigning velocity to Body {}: {:.6}", i + 1, velocity); // Debug assignment
        
        bodies.push(MassBody {
            mass: mass_ratio * earth_mass, // Scale relative to Earth
            position: [x, y, 0.0],
            velocity: [0.0, velocity, 0.0], // Upward for counterclockwise orbits
            radius,
            density: density / 5.51, // Normalize density to [0.0, 1.0]
        });
    }
    // Balance sun's velocity to counteract planet momentum
    let mut total_momentum = [0.0, 0.0, 0.0];
    for body in &bodies[1..] { // Skip sun
        total_momentum[0] += body.mass * body.velocity[0];
        total_momentum[1] += body.mass * body.velocity[1];
        total_momentum[2] += body.mass * body.velocity[2];
    }
    bodies[0].velocity = [
        -total_momentum[0] / bodies[0].mass,
        -total_momentum[1] / bodies[0].mass,
        -total_momentum[2] / bodies[0].mass,
    ];

    /* ------------------------------------------------------------------
     * 3️⃣ Main loop setup
     * ------------------------------------------------------------------ */
    let mut event_pump = sdl_context.event_pump()?;
    let center = [WINDOW_WIDTH / 2.0, WINDOW_HEIGHT / 2.0, 0.0];
    let mut camera_distance: f64 = 2000.0;
    let mut azimuth: f64 = 0.0;
    let mut elevation: f64 = 30.0;
    let mut mouse_pressed = false;
    let fov_y: f64 = 60.0; // degrees
    let tan_fov = (fov_y.to_radians() / 2.0).tan();
    let focal = (WINDOW_HEIGHT / 2.0) / tan_fov;

    'running: loop {
        // ----- 3.1 Handle input -----
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::MouseButtonDown { mouse_btn: MouseButton::Left, .. } => mouse_pressed = true,
                Event::MouseButtonUp { mouse_btn: MouseButton::Left, .. } => mouse_pressed = false,
                Event::MouseMotion { xrel, yrel, .. } if mouse_pressed => {
                    azimuth += xrel as f64 * 0.5;
                    elevation -= yrel as f64 * 0.5;
                    elevation = elevation.clamp(-89.0, 89.0);
                }
                Event::MouseWheel { y, .. } => {
                    camera_distance -= (y as f64) * 100.0;
                    camera_distance = camera_distance.max(100.0);
                }
                _ => {}
            }
        }
        physics_step(&mut bodies);
        // Log body positions, velocities, and distances
        for (idx, body) in bodies.iter().enumerate() {
            let distance = ((body.position[0] - center[0]).powi(2) + (body.position[1] - center[1]).powi(2) + (body.position[2] - center[2]).powi(2)).sqrt();
            println!(
                "Body {}: pos=({:.2}, {:.2}, {:.2}), vel=({:.2}, {:.2}, {:.2}), dist={:.2}",
                idx, body.position[0], body.position[1], body.position[2], body.velocity[0], body.velocity[1], body.velocity[2], distance
            );
        }
        // Compute camera position
        let rad_az = azimuth.to_radians();
        let rad_el = elevation.to_radians();
        let cam_x = center[0] + camera_distance * rad_el.cos() * rad_az.cos();
        let cam_y = center[1] + camera_distance * rad_el.cos() * rad_az.sin();
        let cam_z = center[2] + camera_distance * rad_el.sin();
        let camera_pos = [cam_x, cam_y, cam_z];

        // Compute view basis
        let forward = vec3_normalize(vec3_sub(center, camera_pos));
        let world_up = [0.0, 0.0, 1.0];
        let right = vec3_normalize(vec3_cross(forward, world_up));
        let up = vec3_cross(right, forward);

        // ----- 3.3 Render everything -----
        canvas.set_draw_color(Color::RGB(20, 20, 20)); // Dark gray background
        canvas.clear();

        // Collect bodies with their z_cam for sorting (depth)
        let mut depth_sorted: Vec<(f64, usize)> = bodies.iter().enumerate().map(|(idx, body)| {
            let to_point = vec3_sub(body.position, camera_pos);
            let z_cam = vec3_dot(to_point, forward);
            (z_cam, idx)
        }).collect();
        // Sort by decreasing z_cam (far to near)
        depth_sorted.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());

        for &(_, idx) in &depth_sorted {
            let body = bodies[idx];
            let to_point = vec3_sub(body.position, camera_pos);
            let z_cam = vec3_dot(to_point, forward);
            if z_cam < 0.1 {
                continue; // Behind camera or too close
            }
            let x_cam = vec3_dot(to_point, right);
            let y_cam = vec3_dot(to_point, up);
            let proj_x = x_cam / z_cam * focal;
            let proj_y = y_cam / z_cam * focal;
            let screen_x = (WINDOW_WIDTH / 2.0 + proj_x).round() as i32;
            let screen_y = (WINDOW_HEIGHT / 2.0 - proj_y).round() as i32; // Invert y for SDL coord (y down)
            let proj_radius = (body.radius / z_cam * focal).round() as i32;

            if proj_radius > 0 && screen_x >= 0 && screen_x < WINDOW_WIDTH as i32 && screen_y >= 0 && screen_y < WINDOW_HEIGHT as i32 {
                let color = body.color(idx);
                draw_filled_circle(&mut canvas, (screen_x, screen_y), proj_radius, color);
            }
        }
        canvas.present();
        // ----- 3.4 Frame-rate cap -----
        ::std::thread::sleep(Duration::from_millis(33)); // ~30 fps
    }
    Ok(())
}