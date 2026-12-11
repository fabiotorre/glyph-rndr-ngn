//! Runs the real example programs in a pseudo-terminal: what they paint, how they follow resizes,
//! and that they give the terminal back.
//!
//! Uses the `script` and `stty` tools to get by without extra dependencies, hence Linux only.
#![cfg(target_os = "linux")]

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

#[path = "../../glyphray-terminal/tests/screen/mod.rs"]
mod screen;

use screen::Screen;

const HOUSE: &str = concat!(
env!("CARGO_MANIFEST_DIR"),
"/../../examples/obj_viewer/house.obj"
);
/// Starts every full paint. The examples leave the top left cell alone otherwise.
const HOME: &[u8] = b"\x1b[1;1H";
const TIMEOUT: Duration = Duration::from_secs(30);
/// Long enough for a few frames.
const MOMENT: Duration = Duration::from_millis(120);

/// Path of an example program.
///
/// Builds them all on first use, as `cargo test --test examples` alone would not.
fn example(name: &str) -> PathBuf {
    static DIRECTORY: OnceLock<PathBuf> = OnceLock::new();
    let directory = DIRECTORY.get_or_init(|| {
        // This test is at <target>/<profile>/deps/examples-<hash>.
        let test = std::env::current_exe().unwrap();
        let target = test.ancestors().nth(3).unwrap();
        let status = Command::new(env!("CARGO"))
            .args(["build", "--quiet", "--package", "glyphray", "--examples"])
            .arg("--target-dir")
            .arg(target)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .status()
            .unwrap();
        assert!(status.success());
        target.join("debug/examples")
    });
    directory.join(name)
}

struct Session {
    child: Child,
    /// Path of the pseudo-terminal.
    tty: String,
    chunks: Receiver<Vec<u8>>,
    output: Vec<u8>,
    size: (usize, usize),
    /// Where the last full paint starts in `output`.
    paint: usize,
}

impl Session {
    fn start(name: &str, arguments: &str, width: usize, height: usize) -> Self {
        let command = format!(
            "tty; stty cols {width} rows {height}; exec '{}' {arguments}",
            example(name).display()
        );
        let mut child = Command::new("script")
            .args(["--quiet", "--flush", "--return", "--command", &command])
            .arg("/dev/null")
            .env("SHELL", "/bin/sh")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("these tests need `script` from util-linux");

        let mut stdout = child.stdout.take().unwrap();
        let (sender, chunks) = channel();
        std::thread::spawn(move || {
            let mut buffer = [0; 65536];
            while let Ok(count @ 1..) = stdout.read(&mut buffer) {
                if sender.send(buffer[..count].to_vec()).is_err() {
                    break;
                }
            }
        });

        let mut session = Self {
            child,
            tty: String::new(),
            chunks,
            output: Vec::new(),
            size: (width, height),
            paint: 0,
        };
        session.wait_for_paint(0);
        let text = String::from_utf8_lossy(&session.output);
        session.tty = text.lines().next().unwrap().trim().to_owned();
        session
    }

    /// Wait until `needle` has appeared `count` times after position `from`. Returns the position of
    /// the last one.
    fn wait_for(&mut self, needle: &[u8], count: usize, from: usize) -> usize {
        let deadline = Instant::now() + TIMEOUT;
        let (mut position, mut found) = (from, 0);
        loop {
            while let Some(offset) = find(&self.output[position..], needle) {
                position += offset;
                found += 1;
                if found == count {
                    return position;
                }
                position += needle.len();
            }
            // Only look at new output next time, and at an occurrence cut in half.
            position = position.max((self.output.len() + 1).saturating_sub(needle.len()));

            let left = deadline.saturating_duration_since(Instant::now());
            match self.chunks.recv_timeout(left) {
                Ok(chunk) if !left.is_zero() => self.output.extend(chunk),
                result => {
                    let needle = String::from_utf8_lossy(needle);
                    let end = self.output.len().saturating_sub(500);
                    let output = String::from_utf8_lossy(&self.output[end..]);
                    panic!(
                        "{found} of {count} {needle:?}, {:?}: {output:?}",
                        result.err()
                    );
                }
            }
        }
    }

    /// Wait for a complete full paint at the current size.
    fn wait_for_paint(&mut self, from: usize) {
        self.paint = self.wait_for(HOME, 1, from);
        // One reset after each cell and one after each row.
        let (width, height) = self.size;
        self.wait_for(b"\x1b[0m", (width + 1) * height, self.paint);
    }

    /// Collect some more output, so that several differential frames are included.
    fn run_for(&mut self, duration: Duration) {
        let deadline = Instant::now() + duration;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.chunks.recv_timeout(left) {
                Ok(chunk) => self.output.extend(chunk),
                Err(RecvTimeoutError::Timeout) => break,
                Err(err) => panic!("example stopped: {err}"),
            }
        }
    }

    /// Resize the terminal and wait for the repaint.
    fn resize(&mut self, width: usize, height: usize) {
        // In two steps, as that is what `stty` does in any case.
        for (setting, size) in [("cols", (width, self.size.1)), ("rows", (width, height))] {
            if size == self.size {
                continue;
            }
            self.size = size;
            let value = if setting == "cols" { width } else { height };
            let from = self.output.len();
            let status = Command::new("stty")
                .args(["-F", &self.tty, setting, &value.to_string()])
                .status()
                .unwrap();
            assert!(status.success());
            self.wait_for_paint(from);
        }
    }

    /// What the terminal shows after the last full paint and everything since.
    fn screen(&self) -> Screen {
        // The last sequence may not have arrived completely.
        let end = self.output.iter().rposition(|&byte| byte == 0x1b).unwrap();
        let mut screen = Screen::new(self.size.0, self.size.1);
        screen.write(&self.output[self.paint..end]);
        screen
    }

    /// Press a key, and check that the example exits cleanly and restores the terminal.
    fn quit_with(mut self, key: &[u8]) {
        let running = self.output.len();
        self.child.stdin.as_mut().unwrap().write_all(key).unwrap();
        self.wait_for(b"\x1b[?1049l", 1, running);
        let deadline = Instant::now() + TIMEOUT;
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            assert!(Instant::now() < deadline, "still running");
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(status.success(), "{status}");

        // Alternate screen, hidden cursor and no line wrap, each undone at the end.
        for (on, off) in [
            ("\x1b[?1049h", "\x1b[?1049l"),
            ("\x1b[?25l", "\x1b[?25h"),
            ("\x1b[?7l", "\x1b[?7h"),
        ] {
            let on = find(&self.output, on.as_bytes()).expect("set up");
            let off = find(&self.output, off.as_bytes()).expect("restored");
            assert!(on < running && off >= running);
        }
    }
}

/// Also when a test fails: ending `script` closes the pseudo-terminal, which ends the example.
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Bounds of the cells that show something, as `[left, right, top, bottom]`.
fn extent(screen: &Screen) -> [usize; 4] {
    let lit = |i: &usize| screen.cells[*i].glyph != ' ';
    let cells: Vec<usize> = (0..screen.cells.len()).filter(lit).collect();
    let xs = cells.iter().map(|i| i % screen.width);
    let ys = cells.iter().map(|i| i / screen.width);
    [
        xs.clone().min().expect("nothing on screen"),
        xs.max().unwrap(),
        ys.clone().min().unwrap(),
        ys.max().unwrap(),
    ]
}

/// The model must be centered, reasonably large, and not cut off anywhere.
fn assert_framed(screen: &Screen, what: &str) {
    let (width, height) = (screen.width, screen.height);
    let [left, right, top, bottom] = extent(screen);
    let bounds = format!("{what} at {width}x{height}: {left}..={right}, {top}..={bottom}");
    assert!(left > 0 && right < width - 1, "cut off: {bounds}");
    assert!(top > 0 && bottom < height - 1, "cut off: {bounds}");
    let center = ((left + right) as f32 / 2.0, (top + bottom) as f32 / 2.0);
    assert!(
        (center.0 / width as f32 - 0.5).abs() < 0.12,
        "off center: {bounds}"
    );
    assert!(
        (center.1 / height as f32 - 0.5).abs() < 0.12,
        "off center: {bounds}"
    );
    let filled = ((right - left) as f32 / width as f32).max((bottom - top) as f32 / height as f32);
    assert!(filled > 0.35, "too small: {bounds}");
}

fn check_model_example(name: &str, arguments: &str, key: &[u8]) {
    let mut session = Session::start(name, arguments, 80, 24);
    let first = session.screen();
    session.run_for(MOMENT);
    let later = session.screen();
    assert_framed(&later, name);
    assert!(first.cells != later.cells, "{name} does not move");
    // Wider, narrower than tall, and back.
    for (width, height) in [(140, 40), (40, 45), (30, 60), (80, 24)] {
        session.resize(width, height);
        session.run_for(MOMENT);
        assert_framed(&session.screen(), name);
    }
    session.quit_with(key);
}

#[test]
fn cube() {
    check_model_example("cube", "", b"q");
}

#[test]
fn cube_with_options() {
    check_model_example("cube", "--encoder quadrant --cell-aspect 0.6", b"\x03");
}

#[test]
fn obj_viewer() {
    let arguments = format!("--model '{HOUSE}' --encoder half-block");
    check_model_example("obj_viewer", &arguments, b"\x1b");
}

#[test]
fn corridor_fills_the_screen() {
    let mut session = Session::start("corridor", "--encoder half-block", 80, 24);
    for (width, height) in [(100, 30), (50, 50)] {
        session.resize(width, height);
        session.run_for(MOMENT);
        let [left, right, top, bottom] = extent(&session.screen());
        assert_eq!([left, right, top, bottom], [0, width - 1, 0, height - 1]);
    }
    session.quit_with(b"Q");
}

#[test]
fn bad_arguments_are_reported_without_touching_the_terminal() {
    for (name, arguments, expected) in [
        ("obj_viewer", vec!["--model", "no/such.obj"], "no/such.obj"),
        ("obj_viewer", vec![], "--model"),
        (
            "cube",
            vec!["--cell-aspect", "0"],
            "must be a number above 0",
        ),
    ] {
        let output = Command::new(example(name))
            .args(arguments)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let message = String::from_utf8(output.stderr).unwrap();
        assert!(message.contains(expected), "{message}");
    }
}
