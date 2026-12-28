fn down_sprint(game:&crate::game::Game<'_>,mapping:&str,value:bool)->bool{
    use crate::game::down_client as m;
    value || (mapping=="key.sprint" && game.native_on(m::ID) && game.native_playing() && m::state().active(7))
}
