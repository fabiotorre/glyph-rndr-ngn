use std::io::{self, Write};
use std::time::Duration;

use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    queue,
    terminal::{
        self, disable_raw_mode, enable_raw_mode, Clear, ClearType, DisableLineWrap, EnableLineWrap,
        EnterAlternateScreen, LeaveAlternateScreen,
    },
};
use glyphray_core::{GlyphRndrNgnError, Result, Rgb, TerminalCell};

use crate::ansi::{cell_sequence, RESET};
use crate::frame::TerminalFrame;

/// Owned terminal session: raw mode, alternate screen, cursor hidden.
///
/// The terminal is restored on drop.
pub struct TerminalSession {
    pub width: u16,
    pub height: u16,
    /// What the terminal shows, or `None` if it needs a full repaint.
    prev_frame: Option<TerminalFrame>,
}

impl TerminalSession {
    pub fn enter() -> Result<Self> {
        // Without raw mode, key presses are held back until Enter.
        enable_raw_mode().map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;

        // Built before the remaining setup so that `Drop` restores the terminal if it fails.
        let mut session = Self {
            width: 0,
            height: 0,
            prev_frame: None,
        };

        // The first poll starts listening for resizes. Doing that before reading the size means
        // that no resize in between goes unnoticed.
        event::poll(Duration::ZERO).map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
        (session.width, session.height) =
            terminal::size().map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;

        let mut out = io::stdout();
        queue!(
            out,
            EnterAlternateScreen,
            Hide,
            DisableLineWrap,
            Clear(ClearType::All)
        )
            .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
        out.flush()
            .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;

        Ok(session)
    }

    /// Paints the full frame at first and after a resize, otherwise only the cells that changed.
    pub fn present(&mut self, backend: &mut TerminalBackend, frame: &TerminalFrame) -> Result<()> {
        match &mut self.prev_frame {
            Some(prev) if prev.same_size(frame) => backend.present_diff(frame, prev),
            prev => {
                backend.present_full(frame)?;
                *prev = Some(frame.clone());
                Ok(())
            }
        }
    }

    /// Current terminal size in cells, as of the last [`Self::poll_quit`].
    pub fn cell_size(&self) -> (usize, usize) {
        (self.width as usize, self.height as usize)
    }

    /// Handle all pending terminal events; returns whether the user asked to quit.
    ///
    /// This is also what notices resizes, so compare [`Self::cell_size`] with the frame afterwards.
    pub fn poll_quit(&mut self) -> Result<bool> {
        let mut timeout = Duration::from_millis(1);
        while event::poll(timeout).map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))? {
            let event = event::read().map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
            if self.handle_event(&event) {
                return Ok(true);
            }
            timeout = Duration::ZERO;
        }
        Ok(false)
    }

    /// Returns whether the event asks to quit.
    fn handle_event(&mut self, event: &Event) -> bool {
        match event {
            Event::Key(key) => is_quit_key(key),
            Event::Resize(width, height) => {
                (self.width, self.height) = (*width, *height);
                // Terminals may move, cut off or clear cells, even if the size ends up the same.
                self.prev_frame = None;
                false
            }
            _ => false,
        }
    }
}

/// Q, Esc, or Ctrl+C (raw mode delivers Ctrl+C as a key press instead of an interrupt signal).
fn is_quit_key(key: &KeyEvent) -> bool {
    match key.code {
        KeyCode::Char('q' | 'Q') | KeyCode::Esc => true,
        KeyCode::Char('c' | 'C') => key.modifiers.contains(KeyModifiers::CONTROL),
        _ => false,
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = queue!(out, Show, EnableLineWrap, LeaveAlternateScreen,);
        let _ = out.flush();
        let _ = disable_raw_mode();
    }
}

/// Writes frames to stdout.
#[derive(Debug, Default)]
pub struct TerminalBackend;

impl TerminalBackend {
    pub fn new() -> Self {
        Self
    }

    /// Paint every cell.
    pub fn present_full(&mut self, frame: &TerminalFrame) -> Result<()> {
        let mut out = io::stdout();
        Self::write_full(&mut out, frame)?;
        out.flush()
            .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
        Ok(())
    }

    fn write_full(out: &mut impl Write, frame: &TerminalFrame) -> Result<()> {
        queue!(out, crossterm::cursor::MoveTo(0, 0))
            .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;

        for y in 0..frame.height {
            for x in 0..frame.width {
                let cell = frame
                    .get(x, y)
                    .cloned()
                    .unwrap_or_else(|| TerminalCell::blank(Rgb::BLACK));
                let seq = cell_sequence(&cell);
                write!(out, "{seq}").map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
            }
            // No newline after the last row: it would scroll the whole screen up by one.
            let row_end = if y + 1 < frame.height { "\r\n" } else { "" };
            write!(out, "{RESET}{row_end}")
                .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
        }
        Ok(())
    }

    /// Paint the cells that differ from `prev`, and update it to match `frame`.
    ///
    /// Both must have the same size.
    pub fn present_diff(&mut self, frame: &TerminalFrame, prev: &mut TerminalFrame) -> Result<()> {
        let mut out = io::stdout();
        Self::write_diff(&mut out, frame, prev)?;
        out.flush()
            .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
        Ok(())
    }

    fn write_diff(
        out: &mut impl Write,
        frame: &TerminalFrame,
        prev: &mut TerminalFrame,
    ) -> Result<()> {
        for y in 0..frame.height {
            for x in 0..frame.width {
                let new_cell = frame.get(x, y);
                let old_cell = prev.get(x, y);
                if new_cell != old_cell {
                    if let Some(cell) = new_cell {
                        queue!(out, crossterm::cursor::MoveTo(x as u16, y as u16),)
                            .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
                        let seq = cell_sequence(cell);
                        write!(out, "{seq}")
                            .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
                        prev.set(x, y, cell.clone());
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::Screen;
    use glyphray_core::CellAttributes;

    #[test]
    fn screen_shows_each_frame_after_full_and_diff_paints() {
        let (width, height) = (13, 7);
        let mut state = 7u32;
        let mut random = |limit: u32| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 16) % limit
        };

        let mut frame = TerminalFrame::new(width, height, Rgb::BLACK);
        let mut screen = Screen::new(width, height);
        let mut out = Vec::new();
        TerminalBackend::write_full(&mut out, &frame).unwrap();
        screen.write(&out);
        assert_eq!(screen.cells, frame.cells());

        let mut prev = frame.clone();
        for round in 0..50 {
            // Few values per property, so that cells often differ in just one of them.
            for _ in 0..random(40) {
                let cell = TerminalCell {
                    glyph: ['⣿', '▀', ' '][random(3) as usize],
                    foreground: Rgb::new(random(2) as u8, 0, 255),
                    background: Rgb::new(0, random(2) as u8, 9),
                    attributes: CellAttributes {
                        bold: random(2) == 0,
                        dim: random(2) == 0,
                    },
                };
                frame.set(
                    random(width as u32) as usize,
                    random(height as u32) as usize,
                    cell,
                );
            }
            out.clear();
            TerminalBackend::write_diff(&mut out, &frame, &mut prev).unwrap();
            screen.write(&out);
            assert_eq!(screen.cells, frame.cells(), "round {round}");
            assert_eq!(prev.cells(), frame.cells());

            out.clear();
            TerminalBackend::write_diff(&mut out, &frame, &mut prev).unwrap();
            assert!(out.is_empty(), "repainted an unchanged frame");
        }
    }

    #[test]
    fn full_paint_does_not_scroll() {
        let frame = TerminalFrame::new(4, 3, Rgb::BLACK);
        let mut out = Vec::new();
        TerminalBackend::write_full(&mut out, &frame).unwrap();

        let text = String::from_utf8(out).unwrap();
        assert_eq!(text.matches('\n').count(), frame.height - 1);
        assert!(!text.ends_with('\n'));
    }

    #[test]
    fn resize_updates_size_and_forces_full_repaint() {
        // Not dropped, because that would write to the terminal running the tests.
        let mut session = std::mem::ManuallyDrop::new(TerminalSession {
            width: 80,
            height: 24,
            prev_frame: Some(TerminalFrame::new(80, 24, Rgb::BLACK)),
        });

        let key = |c| Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
        assert!(session.handle_event(&key('q')));
        assert!(!session.handle_event(&key('x')));
        assert!(!session.handle_event(&Event::FocusGained));
        assert!(session.prev_frame.is_some());

        assert!(!session.handle_event(&Event::Resize(100, 30)));
        assert_eq!(session.cell_size(), (100, 30));
        assert!(session.prev_frame.is_none());
    }

    #[test]
    fn quit_keys() {
        let quits = |code, modifiers| is_quit_key(&KeyEvent::new(code, modifiers));

        assert!(quits(KeyCode::Char('q'), KeyModifiers::NONE));
        assert!(quits(KeyCode::Char('Q'), KeyModifiers::SHIFT));
        assert!(quits(KeyCode::Esc, KeyModifiers::NONE));
        assert!(quits(KeyCode::Char('c'), KeyModifiers::CONTROL));

        assert!(!quits(KeyCode::Char('c'), KeyModifiers::NONE));
        assert!(!quits(KeyCode::Enter, KeyModifiers::NONE));
    }
}
