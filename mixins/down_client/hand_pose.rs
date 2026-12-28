fn down_pose(game:&crate::game::Game<'_>,y:&mut f32,z:&mut f32,roll:&mut f32,scale:&mut f32){
    use crate::game::down_client as m;
    if game.native_on(m::ID)&&m::state().active(11){*y-=0.12;*z+=0.08;*roll+=5.0;*scale*=0.88;}
}
