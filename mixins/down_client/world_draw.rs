fn down_world_draw(game:&crate::game::Game<'_>,camera:[f64;3],primitives:&mut horizon_client::world_primitives::WorldPrimitives){
    use crate::game::down_client as m;
    if !game.native_on(m::ID){return;}
    let mut s=m::state();
    let Some(p)=game.native_player()else{return;};
    if s.active(5){for w in s.waypoints.iter().filter(|w|w.dimension==p.dimension){
        if m::pos_dist(w.pos,[p.x,p.y,p.z])<512.0 {
            primitives.beam([w.pos[0],w.pos[1],w.pos[2]],12,0xAA57C7FF);
            primitives.text([w.pos[0],w.pos[1]+2.0,w.pos[2]],w.name.clone(),0xFF57C7FF,1.0).background();
        }
    }}
    if s.active(20)||s.active(21)||s.active(45){
        for (q,name) in s.scan.blocks.iter().take(256){
            let color=if (s.active(20)||s.active(45))&&m::storage_block(name){0xFFFFBA68}else if s.active(21)&&name==&s.target_block{0xFF57C7FF}else{continue};
            let a=q.map(f64::from);let b=a.map(|v|v+1.0);
            primitives.box_outline(a,b,color,1.5);
        }
    }
    if s.active(24){if let Some(q)=s.highlight.take(){let a=q.map(f64::from);primitives.box_outline(a,a.map(|v|v+1.0),0xFF57C7FF,2.0);}}
    if s.active(26){for mob in game.mobs.iter().take(128){
        let at=[mob.position.x,mob.position.y+0.8,mob.position.z];
        if m::pos_dist(at,camera)<64.0{primitives.line(camera,at,0xFF57C7FF,1.0);}
    }}
}
