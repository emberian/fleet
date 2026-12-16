// Append only to an isolated copy of fleetd-tasks/src/goalcriteria.rs.
#[cfg(test)]
mod archaeology_goal_retry {
    use super::*;
    use fleetd_chat::owner_cards::StoreChat;

    fn retry(deliver: bool) {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "fleet-goal-retry-{}-{nonce}-{deliver}",
            std::process::id()
        ));
        std::fs::create_dir_all(root.join("chat")).unwrap();
        let st = Settings::from_values(&Map::new()).unwrap();
        let knobs = Knobs::of(&Map::new());
        let t = Tasks::open(&root);
        let mut record = Record::open(&root, st.clone()).unwrap();
        let mut cards = open_cards(&root, &st).unwrap();
        cards.set_owner_names(["owner".to_owned()]);
        let row = json!({"id":"task/1","kind":"task","title":"Keep one card","owner":"builder","state":"open","rev":1,
            "criteria_goal":true,"goal":{"v":1,"words":"Test the retry","criteria_version":1,"cards":[],
            "criteria":[{"key":"c1","why_test":true,"text":"one card","proof":"count","evidence":[],"version":1}]}});
        append(
            &mut record,
            row.as_object().unwrap().clone(),
            "add",
            "builder",
            Value::Null,
            None,
            false,
        )
        .map_err(stop_text)
        .unwrap();
        let before = record.get("task/1").unwrap().clone();
        // The proposal saw the previous revision. A concurrent writer changed only the next step.
        let mut changed = before.clone();
        changed.insert("next".into(), json!("changed next step"));
        changed.insert("rev".into(), json!(2));
        append(
            &mut record,
            changed,
            "revise",
            "builder",
            Value::Null,
            Some(before.clone()),
            false,
        )
        .map_err(stop_text)
        .unwrap();
        let failure = propose_card(
            &t,
            &mut record,
            &mut cards,
            &before,
            "builder",
            &knobs,
            false,
        )
        .unwrap_err();
        assert!(
            failure.contains("goal binding needs reconciliation")
                && failure.contains("changed under this write"),
            "{failure}"
        );
        cards.book.read().unwrap();
        assert_eq!(cards.book.rows.len(), 1);
        let id = cards.book.rows.keys().next().unwrap().clone();
        cards
            .decide(&id, "yes", "approved", By::Owner("web"), Some(1))
            .unwrap();
        if deliver {
            let chat = StoreChat::new(&root.join("chat"), &root);
            let (sent, _) = cards.deliver(&chat, &id).unwrap();
            assert_eq!(sent["status"], "delivered");
        }
        let mut retry_cards = open_cards(&root, &st).unwrap();
        let current = record.get("task/1").unwrap().clone();
        let (bound, _) = propose_card(
            &t,
            &mut record,
            &mut retry_cards,
            &current,
            "builder",
            &knobs,
            false,
        )
        .unwrap();
        retry_cards.book.read().unwrap();
        let count = retry_cards.book.rows.len();
        eprintln!(
            "delivered={deliver} original={id} bound={} count={count}",
            bound["goal"]["card"]
        );
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(count, 1, "retry duplicated the already answered goal card");
        assert_eq!(bound["goal"]["card"], id);
    }
    #[test]
    fn decided_orphan_is_recovered() {
        retry(false)
    }
    #[test]
    fn delivered_orphan_is_recovered() {
        retry(true)
    }
}
