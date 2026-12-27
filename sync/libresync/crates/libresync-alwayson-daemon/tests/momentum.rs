#![cfg(all(unix, feature = "momentum-server"))]
use std::{
    net::TcpListener,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
struct Guard(Child);
impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
#[test]
fn private_invitation_and_status_survive_restart_without_logging_secrets() {
    let tmp = tempfile::tempdir().unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(tmp.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let addr = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let cmd = |arg: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_libresync-alwayson-daemon"));
        c.arg("--root")
            .arg(tmp.path())
            .args(["--file-keys", "momentum", arg])
            .env("MOMENTUM_ROOT", tmp.path())
            .env("MOMENTUM_LISTEN", addr.to_string())
            .env("MOMENTUM_ENDPOINT", addr.to_string());
        c
    };
    for _ in 0..2 {
        let mut guard = Guard(cmd("serve").stdout(Stdio::null()).spawn().unwrap());
        let t = Instant::now();
        while !cmd("status").output().unwrap().status.success() {
            assert!(guard.0.try_wait().unwrap().is_none(), "server quit");
            assert!(t.elapsed() < Duration::from_secs(6));
            std::thread::sleep(Duration::from_millis(50));
        }
        let qr = cmd("pair-svg").output().unwrap();
        assert!(qr.status.success() && qr.stdout.starts_with(b"<svg") && qr.stderr.is_empty());
        assert!(cmd("cancel").output().unwrap().status.success());
        let qr = cmd("pair").output().unwrap();
        assert!(
            qr.status.success() && qr.stdout.len() > 1024,
            "{}",
            String::from_utf8_lossy(&qr.stderr)
        );
        assert!(cmd("cancel").output().unwrap().status.success());
        let status = cmd("status").output().unwrap();
        assert!(status.status.success());
        let info: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
        assert_eq!(info["linked"], 0);
        assert_eq!(info["running"], true);
        assert!(!String::from_utf8(status.stdout).unwrap().contains("secret"));
    }
}

#[test]
fn refuses_shared_root_without_changing_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    std::fs::set_permissions(tmp.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_libresync-alwayson-daemon"))
        .args(["--file-keys", "momentum", "serve"])
        .env("MOMENTUM_ROOT", tmp.path())
        .env("MOMENTUM_LISTEN", "invalid")
        .env("MOMENTUM_ENDPOINT", "127.0.0.1:52345")
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(
        tmp.path().metadata().unwrap().permissions().mode() & 0o777,
        0o755
    );
    assert!(String::from_utf8_lossy(&result.stderr).contains("owner-only"));
}
