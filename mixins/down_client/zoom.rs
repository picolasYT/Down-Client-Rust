fn down_zoom(game:&crate::game::Game<'_>,zoom:&mut Option<crate::game::native_hooks::NativeZoom>){
    use crate::game::down_client as m;
    if zoom.is_some()||!game.native_on(m::ID)||!game.native_playing(){return;}
    let s=m::state();
    if s.enabled[6]&&s.zoom_held{*zoom=Some(crate::game::native_hooks::NativeZoom{factor:s.zoom_factor,smooth:true,turn:1.0/s.zoom_factor});}
}
