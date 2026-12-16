// Standalone public-API conformance witness; execute in isolated console example target.
fn main() {
    let mut settings = fleetd_console::OwnerDoorSettings::default();
    let overrides = serde_json::json!({
        "owner_web.read_timeout_s": 47,
        "owner_web.exchange_ttl_s": 123,
        "owner_web.max_sessions": 64
    });
    settings.apply_overrides(overrides.as_object().unwrap());
    println!("read_timeout_s={} (requested 47), exchange_ttl_s={} (requested 123), max_sessions={} (requested 64)", settings.read_timeout_s, settings.exchange_ttl_s, settings.max_sessions);
    assert_eq!(settings.max_sessions, 64, "positive control: mapper must run");
    assert_eq!((settings.read_timeout_s, settings.exchange_ttl_s), (47, 123), "advertised settings did not reach runtime fields");
}
