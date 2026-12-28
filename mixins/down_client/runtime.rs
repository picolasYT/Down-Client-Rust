// SPDX-License-Identifier: GPL-3.0-only
use std::sync::{Mutex, OnceLock};
pub const ID: &str = "down_client";
pub const VERSION: &str = "0.4.1";
pub const DESCRIPTION: &str = "Down Client Rust: modular HUD, movement, graphics, tooltips and navigation.";
pub const MODULES: [&str; 54] = ["hud","fps","coordinates","cps","keystrokes","waypoints","zoom","sprint","sneak","parkour","safe-walk","viewmodel","no-render","no-interact","fake-coords","fullbright","fps-boost","nametags","esp","item-esp","storage-esp","block-esp","block-search","better-tooltips","world","name-censor","tracers","panic","freecam","free-look","auto-clicker","trigger-bot","auto-mine","auto-tool","fast-use","fast-break","auto-sign","auto-fish","auto-reconnect","inventory-tweaks","flight","no-slow","air-jump","speed","no-fall","base-finder","xray","chams","auto-armor","auto-totem","aim-assist","kill-aura","auto-mace","instant-rebreak"];
pub const LABELS: [&str; 54] = ["HUD","FPS","Coordinates","CPS","Keystrokes","Waypoints","Zoom","Sprint","Sneak","Parkour","SafeWalk","Viewmodel","No Render","No Interact","Fake Coords","Fullbright","FPS Boost","Nametags","ESP (outline)","Item ESP","Storage ESP","Block ESP","Block Search","Better Tooltips","World (highlight)","Name Censor","Tracers (tracked entities)","Panic Mode","Freecam","FreeLook","AutoClicker (hold attack)","TriggerBot (crosshair)","AutoMine (hold toggle)","AutoTool (hotbar)","FastUse (local)","FastBreak (local)","AutoSign","AutoFish (local bobber)","AutoReconnect","InventoryTweaks (sort)","Flight (local)","NoSlow (local)","AirJump (local)","Speed (local)","NoFall (local)","BaseFinder (storage scan)","Xray (local target blocks)","Chams (local boxes)","AutoArmor (inventory open)","AutoTotem (inventory open)","AimAssist (local mobs)","KillAura (local mobs)","AutoMace (fall selection)","Instant Rebreak (last block)"];
pub const DEFAULTS: [bool;54] = [true,true,true,true,true,true,true,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false];

#[derive(Clone, Debug, PartialEq)]
pub struct Waypoint { pub name: String, pub dimension: String, pub pos: [f64;3] }
#[derive(Debug)]
pub struct State {
    pub enabled: [bool;MODULES.len()],
    pub client_ticks: u64,
    pub camera: Option<CameraState>,
    pub look: [f32;2],
    pub mine_held: bool,
    pub sign: String,
    pub fish_due: u64,
    pub reconnect_before: Option<bool>,
    pub sort_before: Option<bool>,
    pub flight_before: Option<(bool,bool)>,
    pub jump_was: bool,
    pub rebreak: Option<[i32;3]>,
    pub scan: Scan,
    pub fake_offset: [i32;3],
    pub target_block: String,
    pub highlight: Option<[i32;3]>,
    pub graphics: Option<GraphicsBackup>,
    pub fullbright_before: Option<bool>,
    pub censors: Vec<String>,
    pub zoom_held: bool,
    pub zoom_factor: f32,
    pub waypoints: Vec<Waypoint>,
    pub selected: Option<String>,
    pub ticks: u64,
    pub reminder: Option<(u64,String)>,
}
impl Default for State {
    fn default() -> Self { Self {enabled:DEFAULTS,client_ticks:0,camera:None,look:[0.;2],mine_held:false,sign:String::new(),fish_due:0,reconnect_before:None,sort_before:None,flight_before:None,jump_was:false,rebreak:None,scan:Scan::default(),fake_offset:[10000,0,10000],target_block:"minecraft:diamond_ore".into(),highlight:None,graphics:None,fullbright_before:None,censors:Vec::new(),zoom_held:false,zoom_factor:3.0,waypoints:Vec::new(),selected:None,ticks:0,reminder:None} }
}
static STATE: OnceLock<Mutex<State>> = OnceLock::new();
pub fn state() -> std::sync::MutexGuard<'static,State> {
    STATE.get_or_init(|| Mutex::new(State::default())).lock().unwrap_or_else(|p|p.into_inner())
}
impl State {
    pub fn active(&self,i:usize)->bool { self.enabled[i] && !self.enabled[27] }
    pub fn toggle(&mut self, i: usize) -> bool {
        self.enabled[i] = !self.enabled[i];
        if (i==6 && !self.enabled[i]) || i==27 {self.zoom_held=false;}
        self.enabled[i]
    }
    pub fn settings_text(&self) -> String {
        self.enabled.iter().map(|b|if *b {'1'}else{'0'}).collect()
    }
    pub fn load_settings(&mut self, raw: &str) {
        if (raw.len()==7 || raw.len()==28 || raw.len()==46 || raw.len()==MODULES.len()) && raw.bytes().all(|b| b==b'0'||b==b'1') {
            for (i,b) in raw.bytes().enumerate(){self.enabled[i]=b==b'1';}
        }
    }
    pub fn add(&mut self, name: &str, dimension: &str, pos:[f64;3]) -> Result<(), &'static str> {
        if name.is_empty() || name.len()>32 || !name.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'||c=='-') {return Err("Use 1-32 letters, digits, _ or -.");}
        if !pos.iter().all(|v|v.is_finite()) {return Err("Invalid coordinates.");}
        let p=Waypoint{name:name.into(),dimension:dimension.into(),pos};
        if let Some(i)=self.waypoints.iter().position(|w|w.name.eq_ignore_ascii_case(name)) {self.waypoints[i]=p;}
        else {if self.waypoints.len()>=128{return Err("Waypoint limit reached.");} self.waypoints.push(p);}
        self.selected=Some(name.into()); Ok(())
    }
    pub fn remove(&mut self,name:&str)->bool {
        let n=self.waypoints.len();self.waypoints.retain(|w|!w.name.eq_ignore_ascii_case(name));
        if self.selected.as_deref().is_some_and(|s|s.eq_ignore_ascii_case(name)){self.selected=None;}
        n!=self.waypoints.len()
    }
    pub fn guidance(&self,dimension:&str,pos:[f64;3])->Option<String>{
        if !self.active(5){return None;}
        let w=self.waypoints.iter().find(|w|self.selected.as_deref().is_some_and(|s|s.eq_ignore_ascii_case(&w.name))&&w.dimension==dimension)?;
        let d=w.pos.iter().zip(pos).map(|(a,b)|(a-b).powi(2)).sum::<f64>().sqrt();
        Some(format!("{} | {:.0} m | {:.0} {:.0} {:.0}",w.name,d,w.pos[0],w.pos[1],w.pos[2]))
    }
    pub fn schedule(&mut self,ticks:u64,message:String)->bool{
        if !(1..=72000).contains(&ticks)||message.is_empty()||message.len()>120{return false;}
        self.reminder=Some((self.ticks.saturating_add(ticks),message));true
    }
    pub fn tick(&mut self)->Option<String>{
        self.ticks=self.ticks.saturating_add(1);
        if self.reminder.as_ref().is_some_and(|(due,_)|*due<=self.ticks){return self.reminder.take().map(|(_,m)|m);}
        None
    }
    pub fn zoom_step(&mut self, steps:f32) {
        if steps.is_finite(){self.zoom_factor=(self.zoom_factor*1.2_f32.powf(steps.clamp(-10.0,10.0))).clamp(1.5,12.0);}
    }
}
pub fn compass(yaw:f32)->&'static str {
    ["S","SW","W","NW","N","NE","E","SE"][((yaw.rem_euclid(360.0)/45.0).round() as usize)%8]
}
// Scope-bounded world scan: 17x9x17, amortized instead of traversing all chunks per frame.
#[derive(Clone, Debug, Default)]
pub struct Scan { pub origin: Option<[i32;3]>, pub cursor: usize, pub blocks: Vec<([i32;3],String)> }
impl Scan {
    pub fn reset(&mut self){*self=Self::default();}
    pub fn begin(&mut self,at:[i32;3]) {
        if self.origin.is_none_or(|old|old.iter().zip(at).any(|(a,b)|a.abs_diff(b)>4)) {
            self.origin=Some(at);self.cursor=0;self.blocks.clear();
        }
    }
    pub fn next(&mut self)->Option<[i32;3]> {
        let o=self.origin?;let i=self.cursor;
        if i>=2601 {self.cursor=0;return None;}
        self.cursor+=1;
        Some([o[0]+(i%17) as i32-8,o[1]+((i/17)%9) as i32-4,o[2]+(i/153) as i32-8])
    }
    pub fn record(&mut self,pos:[i32;3],name:String,target:&str){
        self.blocks.retain(|(p,_)|*p!=pos);
        if (name==target||storage_block(&name))&&self.blocks.len()<512 { self.blocks.push((pos,name)); }
    }
}
pub fn storage_block(name:&str)->bool {
    matches!(name,"minecraft:chest"|"minecraft:trapped_chest"|"minecraft:ender_chest"|"minecraft:barrel"|"minecraft:hopper"|"minecraft:dispenser"|"minecraft:dropper"|"minecraft:shulker_box")
    || name.starts_with("minecraft:")&&name.ends_with("_shulker_box")
}
pub fn item_kind(kind:&str)->bool{kind=="item"||kind=="minecraft:item"}
pub fn name_alias(id:u32)->String{format!("Player-{:04X}",id%65536)}
pub fn redact(text:&str,names:&[String])->String {
    // Replace only exact identifier tokens, not substrings of innocent words.
    let mut out=String::new();let mut token=String::new();
    let flush=|token:&mut String,out:&mut String| {
        if names.iter().any(|n|n.eq_ignore_ascii_case(token)){out.push_str("Player");}else{out.push_str(token);}
        token.clear();
    };
    for c in text.chars(){if c.is_ascii_alphanumeric()||c=='_'{token.push(c)}else{flush(&mut token,&mut out);out.push(c);}}
    flush(&mut token,&mut out);out
}
#[derive(Clone,Debug)]
pub struct GraphicsBackup {pub clouds:String,pub particles:u8,pub shadows:bool,pub weather:i32,pub biome:i32}
pub fn move_vector(yaw:f32,forward:f32,strafe:f32)->[f64;2] {
    let a=(yaw as f64).to_radians();let f=forward as f64;let s=strafe as f64;
    [-a.sin()*f+a.cos()*s,a.cos()*f+a.sin()*s]
}
pub fn pos_dist(a:[f64;3],b:[f64;3])->f64 {a.iter().zip(b).map(|(x,y)|(x-y).powi(2)).sum::<f64>().sqrt()}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn module_config(){let mut s=State::default();assert!(!s.toggle(0));let v=s.settings_text();let mut t=State::default();t.load_settings(&v);assert!(!t.enabled[0]);t.load_settings("broken");assert!(!t.enabled[0]);}
    #[test] fn waypoint(){let mut s=State::default();assert!(s.add("Base","overworld",[3.,4.,0.]).is_ok());assert!(s.guidance("overworld",[0.;3]).unwrap().contains("5 m"));assert!(s.guidance("nether",[0.;3]).is_none());assert!(s.add("bad name","overworld",[0.;3]).is_err());assert!(s.remove("BASE"));}
    #[test] fn reminder(){let mut s=State::default();assert!(s.schedule(2,"Hi".into()));assert_eq!(s.tick(),None);assert_eq!(s.tick().as_deref(),Some("Hi"));assert_eq!(s.tick(),None);}
    #[test] fn legacy_config_migration(){let mut s=State::default();s.load_settings("1010101");assert!(s.enabled[0]);assert!(!s.enabled[1]);assert!(!s.enabled[7]);s.toggle(27);assert!(!s.active(0));s.toggle(27);assert!(s.active(0));}
    #[test] fn scan_bounds(){let mut s=Scan::default();s.begin([0,64,0]);let mut count=0;while s.next().is_some(){count+=1;}assert_eq!(count,2601);s.record([0,64,0],"minecraft:chest".into(),"minecraft:diamond_ore");assert_eq!(s.blocks.len(),1);s.record([0,64,0],"minecraft:air".into(),"minecraft:diamond_ore");assert!(s.blocks.is_empty());}
    #[test] fn privacy_and_direction(){assert_eq!(redact("Alex Alexander",&["Alex".into()]),"Player Alexander");assert_eq!(move_vector(0.,1.,0.),[0.,1.]);}
    #[test] fn zoom_bounds(){let mut s=State::default();s.zoom_step(100.);assert_eq!(s.zoom_factor,12.);s.zoom_step(f32::NAN);assert_eq!(s.zoom_factor,12.);assert_eq!(compass(-90.),"E");}
}

#[derive(Debug,Clone)]
pub struct CameraState {pub at:[f64;3],pub yaw:f32,pub pitch:f32,pub dimension:String}
pub fn tool_score(block:&str,item:&str)->u8 {
    let preferred=if block.contains("log")||block.contains("wood")||block.contains("planks")||block.contains("chest")||block.contains("bookshelf"){ "_axe" }
      else if block.contains("dirt")||block.contains("sand")||block.contains("gravel")||block.contains("snow")||block.contains("clay"){ "_shovel" }
      else if block.contains("leaves")||block.contains("wool")||block.contains("cobweb"){ "shears" }
      else if block.contains("stone")||block.contains("ore")||block.contains("brick")||block.contains("obsidian")||block.contains("deepslate")||block.contains("metal"){ "_pickaxe" }
      else {return 0;};
    if !item.ends_with(preferred){return 0;}
    if item.ends_with("shears"){return 6;}
    if item.contains("netherite"){7}else if item.contains("diamond"){6}else if item.contains("iron"){5}else if item.contains("golden"){4}else if item.contains("stone"){3}else{2}
}
pub fn camera_step(cam:&mut CameraState, forward:f32,strafe:f32,up:f32,turn:f32,tilt:f32){
    cam.yaw=(cam.yaw+turn*6.).rem_euclid(360.);cam.pitch=(cam.pitch+tilt*6.).clamp(-89.,89.);
    let norm=forward.hypot(strafe).max(1.);
    let v=move_vector(cam.yaw,forward/norm,strafe/norm);
    cam.at[0]+=v[0]*0.4;cam.at[1]+=f64::from(up)*0.4;cam.at[2]+=v[1]*0.4;
}
#[cfg(test)]
mod more_tests{
    use super::*;
    #[test] fn tool_chooses_type(){assert_eq!(tool_score("minecraft:oak_log","minecraft:diamond_pickaxe"),0);assert!(tool_score("minecraft:stone","minecraft:diamond_pickaxe")>tool_score("minecraft:stone","minecraft:wooden_pickaxe"));}
    #[test] fn old_28_config(){let mut s=State::default();s.load_settings(&"1".repeat(28));assert!(s.enabled[27]);assert!(!s.enabled[28]);assert_eq!(s.settings_text().len(),54);}
    #[test] fn camera_moves_and_clamps(){let mut c=CameraState{at:[0.;3],yaw:0.,pitch:88.,dimension:"overworld".into()};camera_step(&mut c,1.,0.,1.,0.,1.);assert_eq!(c.at,[0.,0.4,0.4]);assert_eq!(c.pitch,89.);}
}

pub fn armor_rank(item:&str,index:usize)->u8 {
    let suffix=["_helmet","_chestplate","_leggings","_boots"][index];
    if !item.ends_with(suffix){return 0;}
    if item.contains("netherite"){6}else if item.contains("diamond"){5}else if item.contains("iron"){4}else if item.contains("chainmail"){3}else if item.contains("golden"){2}else if item.contains("leather"){1}else{0}
}
pub fn angle_delta(a:f32,b:f32)->f32{(b-a+180.).rem_euclid(360.)-180.}
#[cfg(test)]
mod equipment_tests{
    use super::*;
    #[test] fn armor_type(){assert_eq!(armor_rank("minecraft:diamond_boots",0),0);assert!(armor_rank("minecraft:diamond_boots",3)>armor_rank("minecraft:iron_boots",3));}
    #[test] fn angle_wrap(){assert_eq!(angle_delta(359.,1.),2.);}
}
