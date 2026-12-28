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
        Some("search")=>{let b=args.next().unwrap_or("");if !b.is_empty()&&b.len()<90&&b.contains(':')&&b.chars().all(|c|c.is_ascii_lowercase()||c.is_ascii_digit()||c=='_'||c==':'||c=='/'){s.target_block=b.into();s.scan.reset();format!("Search target: {}",b)}else{"Usage: /down search minecraft:diamond_ore".into()}},
        Some("coords")=>{let v=args.map(str::parse::<i32>).collect::<Result<Vec<_>,_>>();match v{Ok(v) if v.len()==3=>{s.fake_offset=[v[0],v[1],v[2]];"HUD coordinate offset applied.".into()},_=>"Usage: /down coords <x> <y> <z>".into()}},
        Some("censor")=>{let n=args.next().unwrap_or("");if !n.is_empty()&&n.len()<=32&&n.chars().all(|c|c.is_ascii_alphanumeric()||c=='_')&&s.censors.len()<100{s.censors.push(n.into());"Added local chat alias.".into()}else{"Usage: /down censor <username>".into()}},
        Some("remind")=>{let ticks=args.next().and_then(|a|a.parse::<u64>().ok()).unwrap_or(0);let body=args.collect::<Vec<_>>().join(" ");if s.schedule(ticks,body){"Local reminder scheduled.".into()}else{"Usage: /down remind <1-72000 ticks> <message>".into()}},
        Some("sign")=>{let msg=args.collect::<Vec<_>>().join(" ");if msg.is_empty()||msg.chars().count()>15{"Usage: /down sign <1-15 characters>".into()}else{s.sign=msg;"AutoSign template set.".into()}},
        Some("cancel")=>{s.reminder=None;"Reminder cancelled.".into()},
        _=>"/down modules | toggle <module> | waypoint add/remove/select/list | search <block-id> | coords <x> <y> <z> | censor <name> | remind <ticks> <message> | sign <text> | cancel".into(),
    };
    drop(s);game.native_chat(&format!("[Down] {}",message));
}
