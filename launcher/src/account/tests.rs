use super::*;

#[test]
fn offline_accounts_always_permit_launch_and_java_player_uses_active_name() {
    let mut accounts = Accounts::default();
    assert!(accounts.has_owner(store()));
    assert!(launch(&Endpoints::live(), None, store(), &mut accounts).is_ok());

    let player = java_player().unwrap();
    assert!(!player.name.is_empty());
    assert_eq!(player.uuid.len(), 32);
    assert_eq!(player.token, "0");
    assert!(client_id().is_none());
}
