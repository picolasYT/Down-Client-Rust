// SPDX-License-Identifier: GPL-3.0-only
use std::sync::{Mutex, OnceLock};
pub const ID: &str = "down_client";
pub const VERSION: &str = "0.1.0";
pub const DESCRIPTION: &str = "Down Client Rust: modular HUD, navigation, zoom and local diagnostics.";
pub const MODULES: [&str; 7] = ["hud", "fps", "coordinates", "cps", "keystrokes", "waypoints", "zoom"];
pub const LABELS: [&str; 7] = ["HUD", "FPS", "Coordinates", "CPS", "Keystrokes", "Waypoints", "Zoom"];
pub const DEFAULTS: [bool;7] = [true,true,true,true,true,true,true];

#[derive(Clone, Debug, PartialEq)]
pub struct Waypoint { pub name: String, pub dimension: String, pub pos: [f64;3] }
#[derive(Debug)]
pub struct State {
    pub enabled: [bool;7],
    pub zoom_held: bool,
    pub zoom_factor: f32,
    pub waypoints: Vec<Waypoint>,
    pub selected: Option<String>,
    pub ticks: u64,
    pub reminder: Option<(u64,String)>,
}
impl Default for State {
    fn default() -> Self { Self {enabled:DEFAULTS,zoom_held:false,zoom_factor:3.0,waypoints:Vec::new(),selected:None,ticks:0,reminder:None} }
}
static STATE: OnceLock<Mutex<State>> = OnceLock::new();
pub fn state() -> std::sync::MutexGuard<'static,State> {
    STATE.get_or_init(|| Mutex::new(State::default())).lock().unwrap_or_else(|p|p.into_inner())
}
impl State {
    pub fn toggle(&mut self, i: usize) -> bool {
        self.enabled[i] = !self.enabled[i];
        if i==6 && !self.enabled[i] {self.zoom_held=false;}
        self.enabled[i]
    }
    pub fn settings_text(&self) -> String {
        self.enabled.iter().map(|b|if *b {'1'}else{'0'}).collect()
    }
    pub fn load_settings(&mut self, raw: &str) {
        if raw.len()==7 && raw.bytes().all(|b| b==b'0'||b==b'1') {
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
        if !self.enabled[5]{return None;}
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
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn module_config(){let mut s=State::default();assert!(!s.toggle(0));let v=s.settings_text();let mut t=State::default();t.load_settings(&v);assert!(!t.enabled[0]);t.load_settings("broken");assert!(!t.enabled[0]);}
    #[test] fn waypoint(){let mut s=State::default();assert!(s.add("Base","overworld",[3.,4.,0.]).is_ok());assert!(s.guidance("overworld",[0.;3]).unwrap().contains("5 m"));assert!(s.guidance("nether",[0.;3]).is_none());assert!(s.add("bad name","overworld",[0.;3]).is_err());assert!(s.remove("BASE"));}
    #[test] fn reminder(){let mut s=State::default();assert!(s.schedule(2,"Hi".into()));assert_eq!(s.tick(),None);assert_eq!(s.tick().as_deref(),Some("Hi"));assert_eq!(s.tick(),None);}
    #[test] fn zoom_bounds(){let mut s=State::default();s.zoom_step(100.);assert_eq!(s.zoom_factor,12.);s.zoom_step(f32::NAN);assert_eq!(s.zoom_factor,12.);assert_eq!(compass(-90.),"E");}
}
