use macroquad:: prelude::*;
use smallrand:: StdRng;



struct Player{
    x : i64,
    y : i64,
    timer: f64,
    dir : i32,
    vx : Vec<i64>,
    vy : Vec<i64>,
    etap : i64,
    score : i64,
    can_turn : bool,
}

impl Player {
    



    fn movement(&mut self){
        
        if self.dir == 1 || self.dir == 2{
            if is_key_pressed(KeyCode::Z) || is_key_pressed(KeyCode::W){
                self.dir = 3;
                println!("presed Z");
                self.can_turn = false;
            }
            else if is_key_pressed(KeyCode::S){
                self.dir = 4;
                println!("presed S");
                self.can_turn = false;
            }

        }
         if self.dir == 3 || self.dir == 4{
            if is_key_pressed(KeyCode::D){
                self.dir = 1;
                println!("presed D");
                self.can_turn = false;
            }
            else if is_key_pressed(KeyCode::Q) || is_key_down(KeyCode::A){
                self.dir = 2;
                self.can_turn = false;
                println!("presed Q");
            }

        }
    }
    
    fn player_move(&mut self, dt :  &f64){
        
        
        if self.timer >= 0.15{
            if self.dir == 1{
                self.vx.push(self.x);
                self.vy.push(self.y);
                self.etap += 1;
                self.x += 50;
            }
            if self.dir == 2{
                self.vx.push(self.x);
                self.vy.push(self.y);
                self.etap += 1;
                self.x -= 50;
            }
            if self.dir == 3{
                self.vy.push(self.y);
                self.vx.push(self.x);
                self.etap += 1;
                self.y -= 50;
            }
            if self.dir == 4{
                self.vy.push(self.y);
                self.vx.push(self.x);
                self.etap += 1;
                self.y += 50;
            }
            println!(" etape : {} // ", self.etap);
            
            
            self.can_turn = true;
            
            self.timer = 0.0;
        }
        else{
            self.timer += dt;
            
        }
    }
}


fn window_conf() -> Conf{
    Conf { window_title: ("mini game").to_string(), window_width: (700),
    window_height: (500),window_resizable: false, ..Default::default()// high_dpi: (), fullscreen: (),t()
    //sample_count: (), window_resizable: (), icon: (), platform: () 
    }
}
#[macroquad::main(window_conf)]
async fn main(){
    let mut rng = StdRng::new();
    
    let mut fpx : i32 = rng.range(1..14) * 50;
    let mut fpy : i32 = rng.range(1..10) * 50;
    let mut player = Player{
        x : 0,
        y : 0,
        timer : 0.0,
        dir :1,
        vx : Vec::new(),
        vy : Vec::new(),
        etap : 0,
        score : 0,
        can_turn : true,
    };
    let mut gameover : bool = false;
    let mut delta: f64;
    println!(" = {} and = {}", fpx, fpy);
    loop{
        delta = (get_frame_time()) as f64;
        if player.can_turn{
            player.movement();
        }
        player.player_move( &delta);
        if !gameover{
            draw_rectangle((fpx) as f32, (fpy) as f32, 50.0, 50.0, BLUE);
            draw_rectangle((player.x) as f32, (player.y) as f32, 50.0, 50.0, WHITE);
            
            
            
        }
        
        if player.score > 1 && !gameover{
            for n in 1..player.score{
                let usi = (player.etap - n) as usize;
                draw_rectangle(player.vx[usi] as f32, player.vy[usi] as f32, 50.0, 50.0, RED);
                if player.x == player.vx[usi] && player.y == player.vy[usi]{
                    gameover = true;
                }
            }

        }
        
        draw_text(player.score.to_string(), 50.0, 50.0, 50.0, WHITE);
        if (fpx) as i64 == player.x && (fpy) as i64 == player.y{
            player.score += 1;
            let mut can_spawn_food : bool = false;
            let mut x : i64 = 0;
            let mut y : i64 = 0;
            while !can_spawn_food {
                x = (rng.range(0..14) * 50) as i64;
                y = (rng.range(0..10) * 50) as i64;
                if x  == player.x && y == player.y{

                }else{
                    can_spawn_food = true;
                }
            }
            fpx = (x) as i32;
            fpy = (y) as i32;
            


        }
        if player.x < 0 || player.x > 700{
            gameover = true;
        }
        if player.y < 0 || player.y > 500{
            gameover = true;
        }
       
        if gameover{
            draw_text("GAME OVER \n [SPACE]", 170.0, 250.0, 100.0, RED);
            if is_key_pressed(KeyCode::Space){
                player.x = 0;
                player.y = 0;
                player.dir = 1;
                player.score = 0;
                player.vx.clear();
                player.etap = 0;
                player.vy.clear();
                fpx = rng.range(1..14) * 50;
                fpy = rng.range(1..10) * 50;
                
                gameover = false; 
            }
        }
        
        
        next_frame().await;
    }
}