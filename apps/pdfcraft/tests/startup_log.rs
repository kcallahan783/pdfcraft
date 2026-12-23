#![cfg(target_os = "linux")]
//! Check startup logging without relying on an automation listener.
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Running(Child);
impl Drop for Running {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}

#[test]
fn startup_breadcrumbs_reach_the_portable_log_before_quit() {
    use std::os::unix::fs::PermissionsExt;
    let xvfb = Command::new("Xvfb").args(["-displayfd", "1", "-screen", "0", "1024x768x24", "-nolisten", "tcp"]).stdout(Stdio::piped()).spawn();
    let mut display = match xvfb {
        Ok(p) => Running(p),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && std::env::var_os("CI").is_none() => {
            eprintln!("Xvfb is needed to exercise desktop startup");
            return;
        }
        Err(e) => panic!("start Xvfb: {e}"),
    };
    let mut number = String::new();
    BufReader::new(display.0.stdout.take().unwrap()).read_line(&mut number).unwrap();
    assert!(!number.trim().is_empty(), "Xvfb did not open a display");

    let root = std::env::temp_dir().join(format!("pdfcraft-startup-log-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
    let exe = root.join("pdfcraft");
    let bin = env!("CARGO_BIN_EXE_pdfcraft");
    if std::fs::hard_link(bin, &exe).is_err() {
        std::fs::copy(bin, &exe).unwrap();
    }
    std::fs::write(root.join("portable.txt"), []).unwrap();
    let mut app = Running(
        Command::new(exe)
            .arg("--new-window")
            .env_remove("PDFCRAFT_CONTROL_PORT")
            .env("HOME", &root)
            .env("XDG_RUNTIME_DIR", &root)
            .env("XDG_CONFIG_HOME", &root)
            .env("XDG_DATA_HOME", &root)
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("PDFCRAFT_CONFIG_DIR")
            .env("DISPLAY", format!(":{}", number.trim()))
            .env("PDFCRAFT_RENDERER", "gl")
            .env("RUST_LOG", "info")
            .env("LIBGL_ALWAYS_SOFTWARE", "1")
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + Duration::from_secs(60);
    let log = root.join("PdfCraftData/logs/pdfcraft.log");
    while !std::fs::read_to_string(&log).unwrap_or_default().contains("first UI pass finished") {
        assert!(app.0.try_wait().unwrap().is_none(), "app exited before first frame");
        assert!(Instant::now() < deadline, "first frame timed out");
        std::thread::sleep(Duration::from_millis(100));
    }
    let log = std::fs::read_to_string(log).unwrap();
    let mut rest = log.as_str();
    for stage in [
        "claiming application instance",
        "reading startup preferences",
        "initializing OpenGL",
        "renderer ready, installing fonts and runtime",
        "initializing application and recovery",
        "applying preferences",
        "restoring session and opening requested documents",
        "entering UI event loop",
        "first UI pass finished",
    ] {
        rest = rest.split_once(stage).unwrap_or_else(|| panic!("missing or misordered stage {stage}: {log}")).1;
    }
    drop(app);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn offline_launch_refuses_control_and_update_helpers() {
    for args in [vec!["--control", "0"], vec!["--finish-update"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_pdfcraft")).args(args).output().unwrap();
        assert!(!out.status.success());
        assert!(String::from_utf8_lossy(&out.stderr).contains("disabled in this offline build"));
    }
}
