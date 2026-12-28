fn down_camera(game:&crate::game::Game<'_>,position:&mut [f64;3],yaw:&mut f32,pitch:&mut f32){
    use crate::game::down_client as m;
    if !game.native_on(m::ID)||!game.native_playing(){return;}
    let s=m::state();
    if s.active(28){if let Some(c)=&s.camera{*position=c.at;*yaw=c.yaw;*pitch=c.pitch;}}
    else if s.active(29){*yaw+=s.look[0];*pitch=(*pitch+s.look[1]).clamp(-89.,89.);}
}
