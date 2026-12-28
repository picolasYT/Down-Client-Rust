fn down_client_tick(game:&mut crate::game::Game<'_>){
    use crate::game::down_client as m;
    use winit::{event::MouseButton,keyboard::KeyCode};
    if !game.native_window(){return;}
    let on=game.native_on(m::ID);
    let local=game.integrated.is_some()||game.remote.is_none();
    let mut s=m::state();
    if s.client_ticks==0{if let Some(raw)=game.native_setting(m::ID,"modules"){s.load_settings(&raw);}}
    s.client_ticks=s.client_ticks.wrapping_add(1);
    let now=s.client_ticks;
    if on&&s.active(38){
        if s.reconnect_before.is_none(){s.reconnect_before=Some(game.settings.extras.auto_reconnect);}
        game.settings.extras.auto_reconnect=true;
    }else if let Some(old)=s.reconnect_before.take(){game.settings.extras.auto_reconnect=old;}
    if on&&s.active(39){
        if s.sort_before.is_none(){s.sort_before=Some(game.settings.extras.sort);}
        game.settings.extras.sort=true;
    }else if let Some(old)=s.sort_before.take(){game.settings.extras.sort=old;}
    if !(on&&local&&s.active(40)){
        if let Some((may,fly))=s.flight_before.take(){if let Some(p)=game.player.as_mut(){p.may_fly=may;p.flying=fly;}}
    }
    let sign=if on&&s.active(36)&&game.focused&&game.sign_edit.is_some()&&!s.sign.is_empty(){Some(s.sign.clone())}else{None};
    if let Some(msg)=sign{
        drop(s);
        game.sign_input(None,Some(&msg));
        game.close_sign_editor();
        return;
    }
    if !on||!game.native_playing()||!game.focused||game.player.is_none(){
        s.camera=None;s.look=[0.;2];s.jump_was=false;s.fish_due=0;
        if s.mine_held{s.mine_held=false;drop(s);let _=game.play_mouse(MouseButton::Left,false);}
        return;
    }
    let axis=|a,b| (game.physical_keys.contains(&a) as u8) as f32-(game.physical_keys.contains(&b) as u8) as f32;
    let turn=axis(KeyCode::ArrowRight,KeyCode::ArrowLeft);
    let tilt=axis(KeyCode::ArrowDown,KeyCode::ArrowUp);
    let forward=axis(KeyCode::KeyW,KeyCode::KeyS);
    let strafe=axis(KeyCode::KeyD,KeyCode::KeyA);
    let up=axis(KeyCode::Space,KeyCode::ShiftLeft);
    if s.active(28){
        let p=game.native_player().unwrap();
        if s.camera.as_ref().is_none_or(|c|c.dimension!=p.dimension){
            s.camera=Some(m::CameraState{at:[p.x,p.y+f64::from(game.eye),p.z],yaw:p.yaw,pitch:p.pitch,dimension:p.dimension.into()});
        }
        if let Some(cam)=s.camera.as_mut(){m::camera_step(cam,forward,strafe,up,turn,tilt);}
    }else{s.camera=None;}
    if s.active(29){s.look[0]=(s.look[0]+turn*6.).rem_euclid(360.);s.look[1]=(s.look[1]+tilt*6.).clamp(-89.,89.);}
    else{s.look=[0.;2];}
    let detached=s.active(28);
    let jump=game.physical_keys.contains(&KeyCode::Space);
    let jump_edge=jump&&!s.jump_was;s.jump_was=jump;
    if local&&!detached{
        let flight=s.active(40);let speed=s.active(43);let airjump=s.active(42);let nofall=s.active(44);
        if let Some(p)=game.player.as_mut(){
            if flight&&!p.spectator{if s.flight_before.is_none(){s.flight_before=Some((p.may_fly,p.flying));}p.may_fly=true;p.flying=true;}
            if airjump&&jump_edge&&!p.flying&&!p.spectator{p.velocity.y=0.42;}
            if speed&&!p.flying&&(forward!=0.||strafe!=0.){p.velocity.x=(p.velocity.x*1.20).clamp(-0.45,0.45);p.velocity.z=(p.velocity.z*1.20).clamp(-0.45,0.45);}
            if nofall&&p.velocity.y< -0.48{p.velocity.y=-0.48;p.fall_distance=0.;}
        }
        if s.active(34){game.use_delay=0;}
    }
    let target=if !detached{game.pick()}else{None};
    let entity=if !detached{game.pick_entity_hit().flatten().is_some()}else{false};
    let attack=game.physical_buttons.contains(&MouseButton::Left);
    if !detached&&s.active(33)&&(attack||s.active(32)){
        if let Some(hit)=target.as_ref(){
            let block=game.native_block(hit.pos);
            let mut best=game.selected;
            let mut score=game.inventory.get(best).and_then(Option::as_ref).map_or(0,|item|m::tool_score(&block,&item.item));
            for (i,slot) in game.inventory.iter().take(9).enumerate(){if let Some(item)=slot{let next=m::tool_score(&block,&item.item);if next>score{best=i;score=next;}}}
            if score>0{game.selected=best;}
        }
    }
    let mining=!detached&&s.active(32)&&target.is_some()&&!entity&&!game.settings.toggle_attack;
    let release=s.mine_held&&!mining&&!attack;
    let begin=mining&&!s.mine_held&&!attack;
    s.mine_held=mining&&!attack;
    let click=!detached&&now%3==0&&!game.settings.toggle_attack&&!mining&&((s.active(30)&&attack)||(s.active(31)&&entity));
    let rod=local&&game.main_hand_rod()&&!detached&&s.active(37)&&!game.settings.toggle_use;
    let mut fish=false;
    if rod {
        if game.hook_status().and_then(|v|v.get("nibble").and_then(|n|n.as_i64())).unwrap_or(0)>0&&now>=s.fish_due{
            fish=true;s.fish_due=now+12;
        }else if game.hook.is_none()&&now>=s.fish_due{fish=true;s.fish_due=now+20;}
    }else{s.fish_due=0;}
    drop(s);
    if release{let _=game.play_mouse(MouseButton::Left,false);}
    if begin||click{let _=game.play_mouse(MouseButton::Left,true);if click&&!attack{let _=game.play_mouse(MouseButton::Left,false);}}
    if fish{let _=game.play_mouse(MouseButton::Right,true);let _=game.play_mouse(MouseButton::Right,false);}
}
