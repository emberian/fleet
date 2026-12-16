// Append as a test-only module to goalcriteria.rs in the isolated Linux copy.
#[cfg(test)]
mod archaeology_goal_delivery_probe {
    use super::*;
    use fleetd_chat::owner_cards::{By, Cards, StoreChat, DECISIONS_LEDGER};
    use fleetd_infra::ledger::Bounds;

    #[test]
    fn delivering_the_approval_does_not_revoke_goal_approval() {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("fleet-goal-delivery-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(root.join("chat")).unwrap();
        let mut cards = Cards::new(root.join(DECISIONS_LEDGER), Bounds::default());
        cards.set_owner_names(["owner".to_owned()]);
        let chat = StoreChat::new(&root.join("chat"), &root);
        let card = cards.file_decision(
            "Criteria for the test goal", "WORDS: retain approval after notifying the seat",
            vec![json!({"key":"yes", "label":"Yes, done means these", "consequence":"Measure and report"})],
            "builder", vec!["task/1".into(), "goal-criteria:v1".into()], None,
        ).unwrap();
        let id = card["id"].as_str().unwrap().to_owned();
        let goal = json!({"card":id,"card_rev":1});
        cards.decide(&id, "yes", "approved", By::Owner("web"), Some(1)).unwrap();
        let before = approved_at(goal.as_object().unwrap(), &cards);
        assert!(before.is_some(), "positive control: the actual decided card is an approved goal");
        let (delivered, _) = cards.deliver(&chat, &id).unwrap();
        assert_eq!(delivered["status"], "delivered");
        let after = approved_at(goal.as_object().unwrap(), &cards);
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(after, before, "successful notification revoked approval of the same card revision");
    }
}
