use macroquad::prelude::*;

#[macroquad::main("walk")]
async fn main(){
    let mut x:f32 = 100.0;
    let mut y:f32 = 100.0;
    let player = 15.0;

    let speed = 100000000000.0;
    loop{

        if is_key_down(KeyCode::W){
            y -= 10.0;
        }
        if is_key_down(KeyCode::A){
            x -= 10.0;
        }
        if is_key_down(KeyCode::S){
            y += 10.0;
        }
        if is_key_down(KeyCode::D){
            x += 10.0;
        }

        x = x.clamp(0.0,screen_width()- player);

        y = y.clamp(0.0,screen_height()- player);


            
    


        clear_background(GREEN);
        draw_rectangle(x, y, player,player, PINK);


        next_frame().await

    }
}