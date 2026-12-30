use macroquad::prelude::*;

#[macroquad::main("walk")]
async fn main(){
    let mut x:f32 = 100.0;
    let mut y:f32 = 100.0;
    let player = 15.0;
    let gravity = 1000.0;
    let jump = -450.0;
    let mut velocity: f32 = 0.0;
    let mut on_ground = false;


    let speed = 100000000000.0;
    loop{
        let dt = get_frame_time();

      
        if is_key_down(KeyCode::A){
            x -= 10.0;
        }
     
        if is_key_down(KeyCode::D){
            x += 10.0;
        }

        x = x.clamp(0.0,screen_width()- player);

        y = y.clamp(0.0,screen_height()- player);


        if is_key_pressed(KeyCode::W) && on_ground{
            velocity = jump;
            on_ground = false;
        }

        velocity += gravity * dt;
        y += velocity * dt;
            
           let floor = screen_height() - player;

        if y >= floor {
            y = floor;
            velocity = 0.0;
            on_ground = true;
        }

    


        clear_background(GREEN);
        draw_rectangle(x, y, player,player, PINK);


        next_frame().await

    }
}