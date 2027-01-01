
use macroquad::prelude::*;
use ::rand::RngExt;

struct Shape {
    size: f32,
    speed: f32,
    x: f32,
    y: f32,
}

impl Shape {
    fn collides_with(&self, other: &Self) -> bool {
        self.rect().overlaps(&other.rect())
    }

    fn rect(&self) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            w: self.size,
            h: self.size,
        }
    }
}

fn draw_player(x: f32, y: f32, size: f32, color: Color) {
    draw_rectangle(x, y, size, size, color);
}

#[macroquad::main("walk")]
async fn main() {
    const MOVEMENT_SPEED: f32 = 500.0;

    let mut player = Shape {
        size: 32.0,
        speed: 500.0,
        x: 80.0,
        y: screen_height(),
    };

    let mut obstacle = Shape {
        size: 32.0,
        speed: 500.0,
        x: screen_width(),
        y: 350.0 - 32.0,
    };

    let jump = -600.0;
    let gravity = 1200.0;
    let mut velocity: f32 = 0.0;
    let mut on_ground = true;
    let ground_y = 350.0;
    let mut gameover = false;

    loop {
        clear_background(WHITE);

        let dt = get_frame_time();

        if !gameover {

            if is_key_pressed(KeyCode::Space) && on_ground {
                velocity = jump;
                on_ground = false;
            }

            // jump
            velocity += gravity * dt;
            player.y += velocity * dt;

            // move obstacle
            obstacle.x -= obstacle.speed * dt * 2.0;

            if obstacle.x < -obstacle.size {
                let mut rng = ::rand::rng();
                let random_distance = rng.random_range(5.0..6.0);

                obstacle.x = screen_width() + random_distance;
            }
            if player.y + player.size >= ground_y {
                player.y = ground_y - player.size;
                velocity = 0.0;
                on_ground = true;
            }

            // collision
            if player.collides_with(&obstacle) {
                gameover = true;
            }
        }

        if gameover && is_key_pressed(KeyCode::R) {
            player.x = 80.0;
            player.y = ground_y - player.size;
            velocity = 0.0;
            on_ground = true;
            obstacle.x = screen_width();
            gameover = false;
        }

        draw_player(player.x, player.y, player.size, YELLOW);

        draw_line(
            0.0,
            ground_y,
            screen_width(),
            ground_y,
            3.0,
            BLACK
        );

        draw_rectangle(
            obstacle.x,
            obstacle.y,
            obstacle.size,
            obstacle.size,
            GREEN,
        );

        if gameover {
            let text = "GAME OVER!";
            let text_dimensions = measure_text(text, None, 50, 1.0);

            draw_text(
                text,
                screen_width() / 2.0 - text_dimensions.width / 2.0,
                screen_height() / 2.0,
                50.0,
                RED,
            );
        }

        next_frame().await;
    }
}
