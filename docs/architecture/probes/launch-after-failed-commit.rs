// Append to fleetd-fab/src/engine.rs in the isolated test copy only.
#[cfg(test)]
mod archaeology_launch_commit {
    use super::*;
    use crate::store::AuditEntry;
    struct FaultStore { live: StoreSnapshot, durable: StoreSnapshot, faults: Arc<AtomicUsize> }
    impl FabStore for FaultStore {
        fn writer_epoch(&self) -> u64 { 1 }
        fn writer_instance(&self) -> &str { "probe" }
        fn snapshot(&self) -> &StoreSnapshot { &self.live }
        fn snapshot_mut(&mut self) -> &mut StoreSnapshot { &mut self.live }
        fn commit(&mut self) -> Result<(), FabError> {
            if self.live.jobs.values().any(|j| j.state == JobState::Running) && self.faults.load(Ordering::SeqCst) == 0 {
                self.faults.fetch_add(1, Ordering::SeqCst);
                self.live = self.durable.clone(); // SqliteStore restores on commit failure.
                return Err(FabError::writer_fenced(1, 2));
            }
            self.durable = self.live.clone(); Ok(())
        }
        fn append_audit(&mut self, _: &str, _: &str, _: &str) -> Result<AuditEntry,FabError> { unreachable!() }
        fn verify_audit_chain(&self) -> Result<u64,FabError> { Ok(0) }
    }
    struct RecordingExecutor { marker: PathBuf, entered: Arc<AtomicBool> }
    impl Executor for RecordingExecutor {
        fn execute(&self, _: &ExecutionRequest) -> Result<ExecutionOutput,FabError> {
            fs::write(&self.marker, "external effect reached after refused commit").unwrap();
            self.entered.store(true, Ordering::SeqCst);
            Err(FabError::internal("probe ends immediately after recording execute"))
        }
        fn cancel_attempt(&self, _: &str) -> Result<bool,FabError> { Ok(false) }
        fn resize_attempt(&self, _: &str, n:u32) -> Result<u32,FabError> { Ok(n) }
    }
    #[test]
    fn running_commit_failure_must_not_launch_executor() {
        let root=std::env::temp_dir().join(format!("fleet-launch-commit-{}-{}",std::process::id(),now_ms()));
        fs::create_dir_all(&root).unwrap();
        let mut snap=StoreSnapshot::new("probe",1,"probe".into());
        snap.settings.insert("job.sandbox".into(),json!("none"));
        let job:JobRecord=serde_json::from_value(json!({
            "job_id":"job-probe","project":"p","repo":"r","submitted_by":"root",
            "command":["true"],"workdir":root.to_str(),"env":{},"state":"DISPATCHED",
            "min_cores":1,"max_cores":1,"allocated_cores":1,"pin_host":"local","strict":false,
            "exclude_hosts":[],"land_priority":false,"assigned_host":"local","current_attempt_id":"att-probe",
            "attempt_count":1,"exit_code":null,"log_path":null,"artifacts":[],"created_ms":now_ms(),
            "reserved_cpus":[],"updated_ms":now_ms(),"finished_ms":null,"displaced_by":null,
            "expected_wall_ms":null,"unsandboxed":true,"executor":"local"
        })).unwrap();
        snap.jobs.insert(job.job_id.clone(),job);
        snap.attempts.insert("att-probe".into(),AttemptRecord {
            attempt_id:"att-probe".into(),job_id:"job-probe".into(),attempt_num:1,host:"local".into(),cores:1,
            state:JobState::Dispatched,exit_code:None,reason:None,log_path:None,started_ms:now_ms(),finished_ms:None,extra:BTreeMap::new()
        });
        let faults=Arc::new(AtomicUsize::new(0));
        let store:Arc<Mutex<Box<dyn FabStore>>>=Arc::new(Mutex::new(Box::new(FaultStore {live:snap.clone(),durable:snap,faults:faults.clone()})));
        let entered=Arc::new(AtomicBool::new(false)); let marker=root.join("executed");
        let executor=Arc::new(RecordingExecutor {marker:marker.clone(),entered:entered.clone()});
        let cfg=FabConfig {data_dir:root.clone(),job_sandbox:"none".into(),..Default::default()};
        let engine=JobEngine::new(cfg,store,executor);
        engine.spawn_attempt(ExecutionRequest {job_id:"job-probe".into(),attempt_id:"att-probe".into(),host:"local".into(),cores:1,
            command:vec!["true".into()],workdir:Some(root.to_string_lossy().into()),source_bare_dir:None,tip:None,env:BTreeMap::new(),
            timeout_secs:Some(1),memory_props:vec![],cpu_claim:Default::default(),cargo_target:Default::default(),input:None,artifacts:vec![]},false);
        let until=Instant::now()+Duration::from_secs(3);
        while Instant::now()<until && faults.load(Ordering::SeqCst)==0 {thread::sleep(Duration::from_millis(5));}
        assert_eq!(faults.load(Ordering::SeqCst),1,"probe never reached the Running commit");
        while Instant::now()<until && !engine.attempts_in_flight.lock().unwrap().is_empty() {thread::sleep(Duration::from_millis(5));}
        let launched=entered.load(Ordering::SeqCst)||marker.exists();
        drop(engine);fs::remove_dir_all(root).unwrap();
        assert!(!launched,"executor executed after Running commit returned WriterFenced and restored Dispatched state");
    }
}
