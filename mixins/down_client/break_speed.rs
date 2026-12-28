fn down_break_speed(game:&crate::game::Game<'_>,speed:&mut f32){
    use crate::game::down_client as m;
    if game.native_window()&&game.native_on(m::ID)&&(game.integrated.is_some()||game.remote.is_none())&&m::state().active(35)&&speed.is_finite()&&*speed>0.0{*speed*=1.8;}
}
