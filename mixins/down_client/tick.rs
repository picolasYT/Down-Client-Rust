fn down_tick(game:&mut crate::game::Game<'_>){
    use crate::game::down_client as m;
    if !game.native_window()||!game.native_on(m::ID){return;}
    let mut s=m::state();
    if game.native_player().is_none(){s.waypoints.clear();s.selected=None;s.reminder=None;s.zoom_held=false;return;}
    if !game.native_playing(){s.zoom_held=false;}
    if s.ticks==0{if let Some(raw)=game.native_setting(m::ID,"modules"){s.load_settings(&raw);}}
    if let Some(msg)=s.tick(){drop(s);game.native_chat(&format!("[Down] {}",msg));}
}
