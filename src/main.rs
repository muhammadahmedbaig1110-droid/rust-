
use macroquad::prelude::*;

#[macroquad::main("walk")]
async fn main() {

  
    let mut player_y: f32 = 300.0;
    let player_size = 40.0;

    let ground_y = 350.0;

   
    let mut velocity_y: f32 = 0.0;
    let gravity = 1200.0;
    let jump_force = -600.0;
    let mut on_ground = true;

  
    let mut obstacle_x: f32 = 800.0;
    let obstacle_width = 25.0;
    let obstacle_height = 45.0;

    
    let speed = 350.0;

    loop {
        let dt = get_frame_time();

      
        if is_key_pressed(KeyCode::Space) && on_ground {
            velocity_y = jump_force;
            on_ground = false;
        }

        velocity_y += gravity * dt;
        player_y += velocity_y * dt;


        if player_y + player_size >= ground_y {
            player_y = ground_y - player_size;
            velocity_y = 0.0;
            on_ground = true;
        }

  
        obstacle_x -= speed * dt;

        if obstacle_x < -obstacle_width {
            obstacle_x = screen_width();
        }

        clear_background(WHITE);

 
        draw_line(
            0.0,
            ground_y,
            screen_width(),
            ground_y,
            3.0,
            BLACK
        );

  
        draw_rectangle(
            80.0,
            player_y,
            player_size,
            player_size,
            DARKGREEN
        );

        draw_rectangle(
            obstacle_x,
            ground_y - obstacle_height,
            obstacle_width,
            obstacle_height,
            GREEN
        );

        draw_text("SPACE TO JUMP", 20.0, 40.0, 25.0, BLACK);

        next_frame().await;
    }
}
