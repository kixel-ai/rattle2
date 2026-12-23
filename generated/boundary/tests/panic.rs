//! That a callback's panic ends the program, as MIR has no destructors that could unwind.
#![cfg(not(any(miri, target_family = "wasm")))]

use std::process::Command;

const CHILD: &str = "RATTLE2_PANICS";

#[test]
fn a_callback_panics() {
    if std::env::var_os(CHILD).is_some() {
        let outcome = std::panic::catch_unwind(|| {
            boundary::count_if(b"abc", &mut |it| {
                if it == b'b' { panic!("in Rust") } else { true }
            })
        });
        println!("it came back: {}", outcome.is_err());
        return;
    }
    let test = std::env::current_exe().expect("this test");
    // The kernel can't start a program for another machine.
    let mut command = match std::env::var_os("RATTLE2_EMULATOR") {
        Some(emulator) => {
            let mut command = Command::new(emulator);
            command.arg(test);
            command
        }
        None => Command::new(test),
    };
    let output = command
        .args(["--exact", "a_callback_panics", "--nocapture"])
        .env(CHILD, "1")
        .output()
        .expect("it runs");
    let (stdout, stderr) = (output.stdout, output.stderr);
    let stdout = String::from_utf8_lossy(&stdout);
    assert!(
        !output.status.success() && !stdout.contains("it came back"),
        "{stdout}"
    );
    assert!(String::from_utf8_lossy(&stderr).contains("in Rust"));
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        const SIGABRT: i32 = 6;
        assert_eq!(output.status.signal(), Some(SIGABRT));
    }
}
