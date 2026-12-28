fn down_key(game:&mut crate::game::Game<'_>,key:&str,pressed:bool){
    use crate::game::down_client as m;
    if !game.native_on(m::ID){return;}
    let mut s=m::state();
    if pressed&&game.native_playing()&&key==game.native_mod_key(m::ID,"panic","key.keyboard.end"){s.toggle(27);game.native_set_setting(m::ID,"modules",&s.settings_text());return;}
    if key==game.native_mod_key(m::ID,"zoom","key.keyboard.c"){s.zoom_held=pressed&&game.native_playing()&&s.active(6);}
    if pressed&&game.native_playing()&&key==game.native_mod_key(m::ID,"hud","key.keyboard.right.shift"){
        s.toggle(0);game.native_set_setting(m::ID,"modules",&s.settings_text());
    }
}
