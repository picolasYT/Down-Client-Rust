fn down_no_slow(game:&mut crate::game::Game<'_>){
    use crate::game::down_client as m;
    if !game.native_window()||!game.native_playing()||!game.focused||!game.native_on(m::ID)||!(game.integrated.is_some()||game.remote.is_none())||!m::state().active(41){return;}
    if let Some(p)=game.player.as_mut(){
        if let Some(factor)=p.item_use_speed.filter(|v|v.is_finite()&&*v>0.0&&*v<1.0){
            let compensation=f64::from(1.0/factor).min(1.5);
            p.velocity.x=(p.velocity.x*compensation).clamp(-0.35,0.35);
            p.velocity.z=(p.velocity.z*compensation).clamp(-0.35,0.35);
        }
    }
}
