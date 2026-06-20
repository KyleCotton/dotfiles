use std::io::{self, Write};
use std::process::{Command, Stdio};

pub fn copy_to_clipboard(text: &str) {
    // `xclip -i` daemonizes to keep serving the clipboard selection after
    // this call returns. If it inherited our stdout/stderr, that lingering
    // process would hold those descriptors open indefinitely - hanging
    // anything reading our output until EOF (a test harness capturing
    // stdout, or `dx fixup | something`). Explicit `Stdio::null()` for both
    // means the daemon holds no descriptor of ours open.
    let mut child = match Command::new("xclip")
        .args(["-i", "-selection", "clipboard"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            tracing::warn!("xclip not found; skipping clipboard copy");
            return;
        }
        Err(e) => {
            tracing::warn!("failed to launch xclip: {e}");
            return;
        }
    };

    if let Some(stdin) = child.stdin.as_mut()
        && stdin.write_all(text.as_bytes()).is_err()
    {
        tracing::warn!("failed to write to xclip's stdin");
    }

    match child.wait() {
        Ok(status) if status.success() => {}
        _ => tracing::warn!("failed to copy to clipboard"),
    }
}
