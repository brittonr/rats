use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use std::io::{IsTerminal as _, Read as _, Write as _};
use std::time::{Duration, Instant};

const EX_SETUP: i32 = 65;
const EX_RUNTIME: i32 = 42;
const TIMEOUT: Duration = Duration::from_secs(5);

fn main() {
    let mode = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "--parent".to_string());
    match mode.as_str() {
        "--fixture" => fixture(false, false),
        "--fixture-runtime-failure" => fixture(true, false),
        "--fixture-setup-failure" => fixture(false, true),
        "--fixture-hang" => hanging_fixture(),
        "--parent" => parent(),
        _ => {
            eprintln!("terminal-smoke-unknown-mode");
            std::process::exit(64);
        }
    }
}

fn fixture(runtime_failure: bool, setup_failure: bool) {
    if setup_failure {
        eprintln!("setup-failure-injected");
        std::process::exit(EX_SETUP);
    }
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        eprintln!("terminal-capability-missing");
        std::process::exit(EX_SETUP);
    }

    print!("\x1b[?1049h\x1b[?25lsetup-ok\r\nframe-1:rats-portability\r\n");
    std::io::stdout().flush().expect("flush finite frame");
    let mut input = [0_u8; 1];
    std::io::stdin()
        .read_exact(&mut input)
        .expect("read one PTY input byte");
    print!("input-ok:{}\r\n", input[0]);
    print!("\x1b[?25h\x1b[?1049lcleanup-ok\r\n");
    std::io::stdout().flush().expect("flush cleanup");
    if runtime_failure {
        eprintln!("runtime-failure-injected");
        std::process::exit(EX_RUNTIME);
    }
}

fn hanging_fixture() {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        std::process::exit(EX_SETUP);
    }
    println!("setup-ok\r\nframe-1:hang");
    std::io::stdout().flush().expect("flush hang frame");
    loop {
        std::thread::sleep(Duration::from_secs(60));
    }
}

fn parent() {
    let normal = run_pty_case("--fixture", CaseExpectation::Success);
    assert_markers(&normal, &["setup-ok", "frame-1", "input-ok", "cleanup-ok"]);

    let runtime = run_pty_case("--fixture-runtime-failure", CaseExpectation::Failure);
    assert_markers(
        &runtime,
        &[
            "setup-ok",
            "frame-1",
            "input-ok",
            "cleanup-ok",
            "runtime-failure-injected",
        ],
    );

    let setup = run_pty_case("--fixture-setup-failure", CaseExpectation::Failure);
    assert_markers(&setup, &["setup-failure-injected"]);
    assert!(!setup.contains("setup-ok"));

    let timeout = run_pty_case("--fixture-hang", CaseExpectation::Timeout);
    assert_markers(&timeout, &["setup-ok", "frame-1"]);

    regular_file_redirection_fails_closed();
    println!("portable-pty-conpty terminal lifecycle smoke passed");
}

#[derive(Clone, Copy)]
enum CaseExpectation {
    Success,
    Failure,
    Timeout,
}

fn run_pty_case(mode: &str, expectation: CaseExpectation) -> String {
    let pty = native_pty_system();
    let pair = pty
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .expect("open actual PTY or ConPTY");
    let executable = std::env::current_exe().expect("current harness executable");
    let mut command = CommandBuilder::new(executable);
    command.arg(mode);
    let mut child = pair
        .slave
        .spawn_command(command)
        .expect("spawn fixture in PTY or ConPTY");
    drop(pair.slave);
    pair.master
        .resize(PtySize {
            rows: 30,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        })
        .expect("resize actual terminal boundary");
    let mut reader = pair.master.try_clone_reader().expect("clone PTY reader");
    let reader_thread = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .expect("read bounded PTY output");
        bytes
    });
    let mut writer = pair.master.take_writer().expect("take PTY writer");
    writer.write_all(b"x\n").expect("send one normalized input");
    writer.flush().expect("flush PTY input");

    let deadline = Instant::now() + TIMEOUT;
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait().expect("poll child") {
            break status;
        }
        if Instant::now() >= deadline {
            timed_out = true;
            child.kill().expect("kill timed-out fixture");
            break child.wait().expect("reap timed-out fixture");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    drop(writer);
    drop(pair.master);
    let bytes = reader_thread.join().expect("join bounded PTY reader");
    assert!(
        bytes.len() <= 16 * 1024,
        "terminal receipt output is bounded"
    );

    match expectation {
        CaseExpectation::Success => assert!(status.success() && !timed_out),
        CaseExpectation::Failure => assert!(!status.success() && !timed_out),
        CaseExpectation::Timeout => assert!(timed_out && !status.success()),
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn regular_file_redirection_fails_closed() {
    let output = std::process::Command::new(std::env::current_exe().expect("current executable"))
        .arg("--fixture")
        .output()
        .expect("launch redirected negative fixture");
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("terminal-capability-missing"),
        "regular-file/pipe execution cannot fabricate terminal success"
    );
}

fn assert_markers(output: &str, markers: &[&str]) {
    for marker in markers {
        assert!(output.contains(marker), "missing bounded marker: {marker}");
    }
}
