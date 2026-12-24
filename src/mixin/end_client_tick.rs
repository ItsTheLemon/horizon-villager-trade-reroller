fn end_client_tick(game: &mut Game<'_>) {
    mod_villager::end_client_tick(&mut crate::game::native_client_session::villager_access::GameAccess(game));
}
