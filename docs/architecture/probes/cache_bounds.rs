// Standalone executable against fleetd_infra; no repository edits required here.
// Root can place this in a temporary example target in the isolated Linux copy.
use std::{fs, io::Write, time::{Duration, SystemTime, UNIX_EPOCH}};
fn main() {
    let path = std::env::temp_dir().join(format!("fleet-cache-bound-probe-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&path).unwrap();
    file.write_all(&[b'x'; 128]).unwrap();
    file.sync_all().unwrap();
    drop(file);
    std::thread::sleep(Duration::from_millis(2100)); // age both mtime and ctime past racy-clean window
    assert_eq!(fleetd_infra::filecache::read_bounded(&path, 256).unwrap().len(), 128);
    let small = fleetd_infra::filecache::read_bounded(&path, 64);
    fs::remove_file(&path).unwrap();
    match small {
        Err(_) => println!("PASS: a cache hit respects the new caller's 64-byte limit"),
        Ok(bytes) => panic!("cache returned {} bytes for a 64-byte bounded read", bytes.len()),
    }
}
