fn down_hud(game:&mut crate::game::Game<'_>,batch:&mut horizon_client::hud::HudBatch,corners:&mut horizon_client::extras_hud::Corners){
    use crate::game::down_client as m;
    use horizon_client::extras::Corner;
    if !game.native_on(m::ID)||!game.native_corner_shown(Corner::TopLeft){return;}
    let s=m::state();
    if !s.enabled[0]{return;}
    let mut lines=vec![format!("DOWN CLIENT {}",m::VERSION)];
    if s.enabled[1]{let (fps,_,low)=game.native_frame_rate();lines.push(format!("FPS {} | 1% {}",fps,low));}
    if let Some(p)=game.native_player(){
        if s.enabled[2]{lines.push(format!("XYZ {:.0} {:.0} {:.0} | {}",p.x.floor(),p.y.floor(),p.z.floor(),m::compass(p.yaw)));}
        if let Some(w)=s.guidance(p.dimension,[p.x,p.y,p.z]){lines.push(w);}
    }
    if s.enabled[3]{let (a,b)=game.native_clicks();lines.push(format!("CPS L {} | R {}",a,b));}
    if s.enabled[4]{
        let keys=["key.forward","key.left","key.back","key.right","key.jump"];
        let labels=keys.iter().map(|k|{let(d,l)=game.native_mapping(k).unwrap_or_default();if d{format!("[{}]",l)}else{l}}).collect::<Vec<_>>().join(" ");
        lines.push(labels);
    }
    if s.zoom_held&&s.enabled[6]{lines.push(format!("Zoom {:.1}x",s.zoom_factor));}
    let w=lines.iter().map(|l|game.native_text_width(l)).fold(0.0_f32,f32::max)+12.0;
    let h=lines.len() as f32*12.0+6.0;
    let (x,y)=corners.place(Corner::TopLeft,w,h);
    game.native_fill(batch,[x,y,w,h],0xD0151924);
    game.native_fill(batch,[x,y,2.0,h],0xFF57C7FF);
    for(i,l) in lines.iter().enumerate(){game.native_text(batch,l,[x+7.0,y+4.0+12.0*i as f32],if i==0{0x57C7FF}else{0xE7EEF8},true);}
}
