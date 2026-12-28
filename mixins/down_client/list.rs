fn down_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::down_client as m;
    mods.push(crate::game::native_hooks::NativeMod { id:m::ID.into(),title:format!("Down Client Rust {}",m::VERSION),description:m::DESCRIPTION.into(),keys:vec![["zoom".into(),"Zoom (hold)".into(),"key.keyboard.c".into()],["hud".into(),"Toggle HUD".into(),"key.keyboard.right.shift".into()],["panic".into(),"Panic toggle".into(),"key.keyboard.end".into()]] });
}
