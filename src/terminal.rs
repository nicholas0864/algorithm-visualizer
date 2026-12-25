use std::io::{self, Read, Write};
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Left,
    Right,
    Up,
    Down,
    Enter,
    Tab,
    Backspace,
    Esc,
    CtrlC,
}

/// Manages terminal raw mode and alternate screen safely without `unsafe`.
pub struct TerminalGuard {
    saved_stty: String,
}

impl TerminalGuard {
    pub fn enter() -> io::Result<Self> {
        let output = Command::new("stty")
            .arg("-g")
            .stdin(Stdio::inherit())
            .output()?;
        if !output.status.success() {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "Failed to read terminal settings (stty -g). Run in an interactive terminal.",
            ));
        }
        let saved_stty = String::from_utf8_lossy(&output.stdout).trim().to_string();

        let status = Command::new("stty")
            .args(["raw", "-echo", "min", "0", "time", "0"])
            .stdin(Stdio::inherit())
            .status()?;
        if !status.success() {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "Failed to enable terminal raw mode.",
            ));
        }

        let mut stdout = io::stdout();
        // Enter alternate screen, hide cursor, clear screen
        write!(stdout, "\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H")?;
        stdout.flush()?;

        Ok(Self { saved_stty })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        // Reset colors, show cursor, leave alternate screen
        let _ = write!(stdout, "\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = stdout.flush();

        if !self.saved_stty.is_empty() {
            let _ = Command::new("stty")
                .arg(&self.saved_stty)
                .stdin(Stdio::inherit())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
}

/// Returns (cols, rows) of the current terminal, falling back to (100, 30).
pub fn terminal_size() -> (usize, usize) {
    if let Ok(out) = Command::new("stty")
        .arg("size")
        .stdin(Stdio::inherit())
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            let mut parts = text.split_whitespace();
            if let (Some(r), Some(c)) = (parts.next(), parts.next()) {
                if let (Ok(rows), Ok(cols)) = (r.parse::<usize>(), c.parse::<usize>()) {
                    return (cols.max(50), rows.max(18));
                }
            }
        }
    }
    (100, 30)
}

/// Reads a single key if available (non-blocking under `stty min 0 time 0`).
pub fn read_key() -> io::Result<Option<Key>> {
    let mut stdin = io::stdin();
    let mut buf = [0u8; 1];
    let n = stdin.read(&mut buf)?;
    if n == 0 {
        return Ok(None);
    }

    match buf[0] {
        3 => Ok(Some(Key::CtrlC)),
        b'\r' | b'\n' => Ok(Some(Key::Enter)),
        b'\t' => Ok(Some(Key::Tab)),
        127 | 8 => Ok(Some(Key::Backspace)),
        27 => {
            let mut seq = [0u8; 2];
            let n1 = stdin.read(&mut seq[0..1])?;
            if n1 == 0 {
                return Ok(Some(Key::Esc));
            }
            if seq[0] == b'[' {
                let n2 = stdin.read(&mut seq[1..2])?;
                if n2 == 0 {
                    return Ok(Some(Key::Esc));
                }
                match seq[1] {
                    b'A' => Ok(Some(Key::Up)),
                    b'B' => Ok(Some(Key::Down)),
                    b'C' => Ok(Some(Key::Right)),
                    b'D' => Ok(Some(Key::Left)),
                    _ => Ok(None),
                }
            } else {
                Ok(Some(Key::Esc))
            }
        }
        b if b.is_ascii() => Ok(Some(Key::Char(b as char))),
        _ => Ok(None),
    }
}
