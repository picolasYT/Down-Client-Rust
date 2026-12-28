fn down_fog(game:&crate::game::Game<'_>,fog_type:horizon_client::fog::FogType,fog:&mut horizon_client::fog::FogData){
    use crate::game::down_client as m;
    if game.native_on(m::ID)&&m::state().active(12)&&matches!(fog_type,horizon_client::fog::FogType::Atmospheric){
        fog.environmental_start=1e6;fog.environmental_end=2e6;
        fog.render_distance_start=1e6;fog.render_distance_end=2e6;
    }
}
