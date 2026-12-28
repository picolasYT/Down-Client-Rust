fn down_tooltip(game:&crate::game::Game<'_>,stack:&horizon_client::items::ItemStack,lines:&mut Vec<(horizon_client::text::Text,u32)>){
    use crate::game::down_client as m;
    if game.native_on(m::ID)&&m::state().active(23){
        lines.push((horizon_client::text::Text::literal(format!("ID: {}",stack.item)),u32::MAX));
        lines.push((horizon_client::text::Text::literal(format!("Count: {} | Damage: {}",stack.count,stack.damage)),u32::MAX));
    }
}
