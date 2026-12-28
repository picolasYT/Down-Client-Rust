fn down_highlight(game:&crate::game::Game<'_>,pos:[i32;3],canceled:&mut bool){
    use crate::game::down_client as m;
    if !game.native_on(m::ID){return;}
    let mut s=m::state();
    if s.active(24){s.highlight=Some(pos);*canceled=true;}
}
