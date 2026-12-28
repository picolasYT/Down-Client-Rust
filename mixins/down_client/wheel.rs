fn down_wheel(game:&crate::game::Game<'_>,steps:f32,claimed:&mut bool){
    use crate::game::down_client as m;
    if *claimed||!game.native_on(m::ID)||!game.native_playing(){return;}
    let mut s=m::state();
    if s.enabled[6]&&s.zoom_held{s.zoom_step(steps);*claimed=true;}
}
