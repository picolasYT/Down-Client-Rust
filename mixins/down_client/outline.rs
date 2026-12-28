fn down_outline(game:&crate::game::Game<'_>,kind:&str,outline:&mut Option<u32>){
    use crate::game::down_client as m;
    if !game.native_on(m::ID){return;}
    let s=m::state();
    if m::item_kind(kind){if s.active(19){*outline=Some(0xFFD05A);}}else if s.active(18){*outline=Some(0x57C7FF);}
}
