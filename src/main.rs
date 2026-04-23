use macroquad::prelude::*;
use macroquad_profiler::profiler;
use spin_sleep::LoopHelper;

use macroquad::experimental::animation::{AnimatedSprite, Animation};

fn window() -> Conf {
    // let mut miniconf = miniquad::conf::Conf::default();
    // miniconf.platform.swap_interval = Some(60);
    let mut conf = Conf {
        window_title: "Game".to_owned(),
        ..Default::default()
    };
    conf.platform.swap_interval = Some(0); // vsync off (1 for on, -1 for adaptive)
    conf.platform.framebuffer_alpha = true;
    conf
}

// CURRENTLY A PROTOTYPE

#[macroquad::main(window)]
async fn main() {
    set_pc_assets_folder("assets");

    let mut player_x = 400.0;
    let mut player_y = 300.0;
    let speed = 120.0; // pixels per second
    let target_fps = 120;
    let mut loop_helper = LoopHelper::builder().build_with_target_rate(target_fps as f64);

    let spritesheet = load_texture("cityman/3/idle.png").await.unwrap();
    let spritesheet2 = load_texture("cityman/3/walk.png").await.unwrap();
    let running_sheet = load_texture("cityman/3/run.png").await.unwrap();
    spritesheet.set_filter(FilterMode::Nearest);
    spritesheet2.set_filter(FilterMode::Nearest);
    running_sheet.set_filter(FilterMode::Nearest);

    let animations = vec![
        Animation {
            name: "idle".to_string(),
            row: 0,
            fps: 10,
            frames: 6,
        },
        Animation {
            name: "walk".to_string(),
            row: 0,
            fps: 10,
            frames: 10,
        },
    ];

    let mut animated_sprite = AnimatedSprite::new(128, 128, &animations, true);
    animated_sprite.set_animation(0);

    let mut face_left = false;
    loop {
        loop_helper.loop_start();
        // 1. Get frame time (for frame-rate independent movement)
        let dt = get_frame_time();

        // 2. Handle input
        let mut dx = 0.0;
        let mut dy = 0.0;
        let mut moved = false;
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            dx += 1.0;
            moved = true;
            face_left = false;
        }
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            dx -= 1.0;
            moved = true;
            face_left = true;
        }
        if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
            dy += 1.0;
            moved = true;
        }
        if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
            dy -= 1.0;
            moved = true;
        }

        // Normalize diagonal movement
        if dx != 0.0 || dy != 0.0 {
            let len = f32::sqrt(dx * dx + dy * dy);
            dx /= len;
            dy /= len;
        }

        let sprint = moved && is_key_down(KeyCode::LeftShift);

        // 3. Update player position
        player_x += dx * (if sprint {speed + 50.0} else {speed}) * dt;
        player_y += dy * (if sprint {speed + 50.0} else {speed}) * dt;

        // Keep on screen
        player_x = player_x.clamp(0.0, screen_width() - 32.0);
        player_y = player_y.clamp(0.0, screen_height() - 32.0);

        // 4. Draw
        // Instead of clear_background(BLACK), do:
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.0, 0.0, 0.00,1.00),
        );

        animated_sprite.update();

        let current_frame = animated_sprite.frame();

        let tex = if sprint {
            &running_sheet
        } else {
            if moved { &spritesheet2 } else { &spritesheet }
        };
        animated_sprite.set_animation(if moved { 1 } else { 0 });

        draw_texture_ex(
            tex,
            player_x,
            player_y,
            WHITE,
            DrawTextureParams {
                flip_x: face_left,
                source: Some(current_frame.source_rect),
                dest_size: Some(vec2(256.0, 256.0)),
                ..Default::default()
            },
        );
        draw_text("Use arrow keys to move", 10.0, 20.0, 20.0, WHITE);
        profiler(Default::default());

        next_frame().await;
        // loop_helper.loop_sleep();
    }
}
