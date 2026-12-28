fn down_censor_chat(game:&mut crate::game::Game<'_>,message:&mut horizon_client::text::Text){
    use crate::game::down_client as m;
    if !game.native_on(m::ID){return;}
    let s=m::state();
    if s.active(25)&&!s.censors.is_empty(){let plain=message.plain();let redacted=m::redact(&plain,&s.censors);if redacted!=plain{*message=horizon_client::text::Text::literal(redacted);}}
}
