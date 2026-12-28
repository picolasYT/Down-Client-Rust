fn down_nametag(game:&crate::game::Game<'_>,entity_id:u32,kind:&str,visible:&mut bool,text:&mut Option<String>){
    use crate::game::down_client as m;
    if !game.native_on(m::ID){return;}
    let s=m::state();
    if s.active(17){*visible=true;}
    if s.active(25)&&(kind=="player"||kind=="minecraft:player"){*text=Some(m::name_alias(entity_id));}
}
