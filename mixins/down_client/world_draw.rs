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
    if s.active(46)&&(game.integrated.is_some()||game.remote.is_none()){
        for (q,_) in s.scan.blocks.iter().filter(|(_,n)|n==&s.target_block).take(256){
            let a=q.map(f64::from);primitives.box_outline(a,a.map(|v|v+1.),0xFF59E8C4,2.).through_walls();
        }
    }
    if s.active(47)&&(game.integrated.is_some()||game.remote.is_none()){
        for mob in game.mobs.iter().take(128){
            let a=[mob.position.x-0.3,mob.position.y,mob.position.z-0.3];
            if m::pos_dist(a,camera)<64.{primitives.filled_box(a,[a[0]+0.6,a[1]+1.8,a[2]+0.6],0x6657C7FF).through_walls();}
        }
    }
    if s.active(24){if let Some(q)=s.highlight.take(){let a=q.map(f64::from);primitives.box_outline(a,a.map(|v|v+1.0),0xFF57C7FF,2.0);}}
    if s.active(26){for mob in game.mobs.iter().take(128){
        let at=[mob.position.x,mob.position.y+0.8,mob.position.z];
        if m::pos_dist(at,camera)<64.0{primitives.line(camera,at,0xFF57C7FF,1.0);}
    }}
}
