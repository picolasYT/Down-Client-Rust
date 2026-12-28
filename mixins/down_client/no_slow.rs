fn down_no_slow(game:&mut crate::game::Game<'_>,value:()){
    let _=value;
    use crate::game::down_client as m;
    if !game.native_window()||!game.native_on(m::ID)||!(game.integrated.is_some()||game.remote.is_none())||!m::state().active(41){return;}
    if let Some(p)=game.player.as_mut(){p.item_use_speed=None;p.item_use_slows_sprint=false;}
}
