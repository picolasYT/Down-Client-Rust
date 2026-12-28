fn down_hand_hide(game:&crate::game::Game<'_>,canceled:&mut bool){
    use crate::game::down_client as m;
    if game.native_on(m::ID)&&{let s=m::state();s.active(12)||s.active(28)}{*canceled=true;}
}
