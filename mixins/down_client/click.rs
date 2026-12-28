fn down_click(game:&mut crate::game::Game<'_>,mod_id:&str,button:usize){
    use crate::game::down_client as m;
    if mod_id!=m::ID||button>=m::MODULES.len(){return;}
    let mut s=m::state();
    if let Some(raw)=game.native_setting(m::ID,"modules"){s.load_settings(&raw);}
    s.toggle(button);
    game.native_set_setting(m::ID,"modules",&s.settings_text());
}
