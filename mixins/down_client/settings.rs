fn down_settings(game: &mut crate::game::Game<'_>,mod_id:&str,buttons:&mut Vec<String>){
    use crate::game::down_client as m;
    if mod_id!=m::ID{return;}
    let mut s=m::state();
    if let Some(raw)=game.native_setting(m::ID,"modules"){s.load_settings(&raw);}
    for (i,label) in m::LABELS.iter().enumerate(){buttons.push(format!("{}: {}",label,if s.enabled[i]{"ON"}else{"OFF"}));}
}
