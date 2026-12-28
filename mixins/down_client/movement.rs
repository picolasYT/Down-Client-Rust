fn down_movement(game:&crate::game::Game<'_>,forward:&mut f32,strafe:&mut f32,jump:&mut bool,sneak:&mut bool){
    use crate::game::down_client as m;
    if !game.native_on(m::ID)||!game.native_playing(){return;}
    let s=m::state();
    if s.active(28){*forward=0.;*strafe=0.;*jump=false;*sneak=false;return;}
    if s.active(8){*sneak=true;}
    if (!s.active(9)&&!s.active(10))||(*forward==0.0&&*strafe==0.0){return;}
    let Some(p)=game.native_player()else{return;};
    let v=m::move_vector(p.yaw,*forward,*strafe);
    let under=[p.x.floor() as i32,(p.y-0.02).floor() as i32,p.z.floor() as i32];
    let ahead=[(p.x+v[0]*0.48).floor() as i32,under[1],(p.z+v[1]*0.48).floor() as i32];
    if ahead!=under && !game.native_block_collision(under).is_empty() && game.native_block_collision(ahead).is_empty(){
        if s.active(10){*sneak=true;}else if s.active(9)&&!*sneak{*jump=true;}
    }
}
