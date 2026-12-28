fn down_interact(game:&mut crate::game::Game<'_>,button:i32,swing_hand:&mut bool,canceled:&mut bool){
    use crate::game::down_client as m;
    if game.native_on(m::ID)&&{let s=m::state();s.active(28)||(s.active(13)&&button==1)}{*swing_hand=false;*canceled=true;}
}
