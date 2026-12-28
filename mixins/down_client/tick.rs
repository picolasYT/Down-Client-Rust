fn down_tick(game:&mut crate::game::Game<'_>){
    use crate::game::down_client as m;
    if !game.native_window(){return;}
    let mut s=m::state();
    let on=game.native_on(m::ID);
    if s.ticks==0{if let Some(raw)=game.native_setting(m::ID,"modules"){s.load_settings(&raw);}}
    // The native Fullbright setting is held off by Horizon on third-party servers; respect it.
    if on&&s.active(15) {
        if s.fullbright_before.is_none(){s.fullbright_before=Some(game.settings.extras.fullbright);}
        game.settings.extras.fullbright=true;game.hold_fullbright();
    } else if let Some(old)=s.fullbright_before.take(){game.settings.extras.fullbright=old;game.hold_fullbright();}
    let mut graphics_changed=false;
    if on&&s.active(16) && s.graphics.is_none() {
        let g=&mut game.settings;
        s.graphics=Some(m::GraphicsBackup{clouds:g.clouds.clone(),particles:g.particles,shadows:g.entity_shadows,weather:g.weather_radius,biome:g.biome_blend});
        g.clouds="false".into();g.particles=2;g.entity_shadows=false;g.weather_radius=0;g.biome_blend=0;graphics_changed=true;
    } else if (!on||!s.active(16)) && s.graphics.is_some() {
        if let Some(old)=s.graphics.take(){let g=&mut game.settings;g.clouds=old.clouds;g.particles=old.particles;g.entity_shadows=old.shadows;g.weather_radius=old.weather;g.biome_blend=old.biome;graphics_changed=true;}
    }
    if graphics_changed {drop(s);game.apply_ui_settings();s=m::state();}
    if !on||game.native_player().is_none(){s.waypoints.clear();s.selected=None;s.reminder=None;s.zoom_held=false;s.scan.reset();s.highlight=None;return;}
    if !game.native_playing(){s.zoom_held=false;}
    if s.active(20)||s.active(21)||s.active(22)||s.active(45)||s.active(46){
        if let Some(p)=game.native_player(){
            s.scan.begin([p.x.floor() as i32,p.y.floor() as i32,p.z.floor() as i32]);
            let target=s.target_block.clone();
            for _ in 0..128 {let Some(pos)=s.scan.next()else{break;};let name=game.native_block(pos);s.scan.record(pos,name,&target);}
        }
    }else{s.scan.reset();}
    if let Some(msg)=s.tick(){drop(s);game.native_chat(&format!("[Down] {}",msg));}
}
