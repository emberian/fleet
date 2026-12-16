// Append to fleetd-gates/src/bridge.rs in isolated test copy only.
#[cfg(test)]
mod archaeology_requested_identity {
    use super::*;
    #[test]
    fn replaying_a_sibling_request_must_not_return_the_live_receipt() {
        let root = std::env::temp_dir().join(format!(
            "fleet-requested-reconcile-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let git = |args: &[&str]| {
            let o = std::process::Command::new("git")
                .args(args)
                .current_dir(&root)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_AUTHOR_NAME", "test")
                .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
                .env("GIT_COMMITTER_NAME", "test")
                .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
                .output()
                .unwrap();
            assert!(
                o.status.success(),
                "{:?}: {}",
                args,
                String::from_utf8_lossy(&o.stderr)
            );
            String::from_utf8_lossy(&o.stdout).trim().to_owned()
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["commit", "-qm", "base", "--allow-empty"]);
        let base = git(&["rev-parse", "HEAD"]);
        git(&["checkout", "-qb", "candidate"]);
        git(&["commit", "-qm", "candidate", "--allow-empty"]);
        let tip = git(&["rev-parse", "HEAD"]);
        let tree = git(&["rev-parse", "HEAD^{tree}"]);
        git(&["checkout", "-q", "main"]);
        git(&["commit", "-qm", "unrelated sibling", "--allow-empty"]);
        let other = git(&["rev-parse", "HEAD"]);
        assert_eq!(git(&["rev-parse", "HEAD^{tree}"]), tree);
        assert!(!std::process::Command::new("git")
            .args(["merge-base", "--is-ancestor", &tip, &other])
            .current_dir(&root)
            .status()
            .unwrap()
            .success());
        let coordinator = GateLandCoordinator::new();
        let version = coordinator
            .declare_trunk(TrunkDeclaration {
                trunk: "trunk".into(),
                project: "p".into(),
                repo: "r".into(),
                repo_id: RepoId::new("p/r").unwrap(),
                repo_path: root.clone(),
                target_ref: "refs/heads/main".into(),
            })
            .unwrap();
        let key = TransitionKey {
            trunk: "trunk".into(),
            destination_ref: "refs/heads/main".into(),
            observed_base: base,
            candidate_tree: tree.clone(),
            declaration_version: version,
        };
        coordinator.state.lock().unwrap().receipts.insert(
            key.clone(),
            PersistedTransitionReceipt {
                key,
                tip_oid: other.clone(),
                attempt: "attempt-original".into(),
                position: 0,
                generation: 1,
                decision_digest: "11".repeat(32),
                receipt_sha256: "22".repeat(32),
                cone_sha256: "33".repeat(32),
                envelope_timestamp_ms: 0,
                repo_id: "p/r".into(),
                checks: vec![],
                phase: TransitionPhase::Prepared,
            },
        );

        // The receipt and live branch agree on other (A). Only the requested tip (B) differs.
        let proposal = |id: &str| {
            coordinator.propose_land(
                "reviewer",
                LandProposalRequest {
                    trunk: "trunk".into(),
                    expected_base_ref: None,
                    expected_declaration_version: Some(version),
                    expected_scope: Some(("p".into(), "r".into())),
                    tip_ref: id.to_owned(),
                    receipt: LandReceipt::ServerJudge,
                    now: UtcTimestamp::now().unwrap(),
                    attempt: "attempt-original".into(),
                    source_bare_path: None,
                },
            )
        };
        let exact = proposal(&other).expect("positive control: exact retry reconciles");
        assert!(exact.reconciled_retry);
        assert_eq!(exact.new_oid, other);
        let result = proposal(&tip);
        let live = git(&["rev-parse", "refs/heads/main"]);
        let observed = result
            .as_ref()
            .map(|r| (r.new_oid.clone(), r.reconciled_retry));
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(live, other);
        assert!(!matches!(&result,Ok(r) if r.reconciled_retry && r.new_oid!=tip),
            "propose_land returned another tip's receipt, requested={tip} live={other} outcome={observed:?}");
    }
}
