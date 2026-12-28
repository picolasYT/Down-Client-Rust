fn down_command(game:&mut crate::game::Game<'_>,command:&str,ran:&mut bool){
    use crate::game::down_client as m;
    if *ran||!game.native_on(m::ID){return;}
    let mut args=command.split_whitespace();
    if args.next()!=Some("down"){return;}
    *ran=true;
    let mut s=m::state();
    let message=match args.next(){
        Some("toggle")=>{let name=args.next().unwrap_or("");match m::MODULES.iter().position(|v|*v==name){Some(i)=>{let on=s.toggle(i);game.native_set_setting(m::ID,"modules",&s.settings_text());format!("{} {}",name,if on{"ON"}else{"OFF"})},None=>format!("Modules: {}",m::MODULES.join(", "))}},
        Some("modules")=>m::MODULES.iter().enumerate().map(|(i,n)|format!("{}:{}",n,if s.enabled[i]{"on"}else{"off"})).collect::<Vec<_>>().join(" | "),
        Some("waypoint")=>match args.next(){
            Some("add")=>match game.native_player(){Some(p)=>match s.add(args.next().unwrap_or(""),p.dimension,[p.x,p.y,p.z]){Ok(())=>"Waypoint saved for this session.".into(),Err(e)=>e.into()},None=>"Enter a world first.".into()},
            Some("remove")=>if s.remove(args.next().unwrap_or("")){"Removed.".into()}else{"Not found.".into()},
            Some("select")=>{let name=args.next().unwrap_or("");if s.waypoints.iter().any(|w|w.name.eq_ignore_ascii_case(name)){s.selected=Some(name.into());"Selected.".into()}else{"Not found.".into()}},
            Some("list")=>if s.waypoints.is_empty(){"No waypoints.".into()}else{s.waypoints.iter().map(|w|w.name.as_str()).collect::<Vec<_>>().join(", ")},
            _=>"waypoint add/remove/select/list".into()
        },
        Some("remind")=>{let ticks=args.next().and_then(|a|a.parse::<u64>().ok()).unwrap_or(0);let body=args.collect::<Vec<_>>().join(" ");if s.schedule(ticks,body){"Local reminder scheduled.".into()}else{"Usage: /down remind <1-72000 ticks> <message>".into()}},
        Some("cancel")=>{s.reminder=None;"Reminder cancelled.".into()},
        _=>"/down modules | toggle <module> | waypoint add/remove/select/list | remind <ticks> <message> | cancel".into(),
    };
    drop(s);game.native_chat(&format!("[Down] {}",message));
}
