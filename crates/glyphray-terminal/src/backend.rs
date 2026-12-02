use std::io::{self, Write};
use std::time::Duration;

use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode, KeyEvent},
    queue,
    terminal::{
        self, Clear, ClearType, DisableLineWrap, EnableLineWrap, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use glyphray_core::{GlyphRndrNgnError, Result, Rgb, TerminalCell};

use crate::ansi::{cell_sequence, RESET};
use crate::frame::TerminalFrame;

/// Owned terminal session with alternate screen and cursor hidden.
pub struct TerminalSession {
    pub width: u16,
    pub height: u16,
    prev_frame: TerminalFrame,
    first_present: bool,
}

impl TerminalSession {
    pub fn enter() -> Result<Self> {
        let (width, height) =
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

        let w = width as usize;
        let h = height as usize;
        Ok(Self {
            width,
            height,
            prev_frame: TerminalFrame::new(w, h, Rgb::BLACK),
            first_present: true,
        })
    }

    /// Paints using full-frame once, then cell diffs.
    pub fn present(&mut self, backend: &mut TerminalBackend, frame: &TerminalFrame) -> Result<()> {
        if self.first_present {
            backend.present_full(frame)?;
            for y in 0..frame.height {
                for x in 0..frame.width {
                    if let Some(cell) = frame.get(x, y) {
                        self.prev_frame.set(x, y, cell.clone());
                    }
                }
            }
            self.first_present = false;
        } else {
            backend.present_diff(frame, &mut self.prev_frame)?;
        }
        Ok(())
    }

    pub fn cell_size(&self) -> (usize, usize) {
        (self.width as usize, self.height as usize)
    }

    pub fn poll_quit(&self) -> Result<bool> {
        if event::poll(Duration::from_millis(1))
            .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?
        {
            if let Event::Key(KeyEvent { code, .. }) =
                event::read().map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?
            {
                return Ok(matches!(
                    code,
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc
                ));
            }
        }
        Ok(false)
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = queue!(out, Show, EnableLineWrap, LeaveAlternateScreen,);
        let _ = out.flush();
    }
}

/// Writes frames to stdout.
#[derive(Debug, Default)]
pub struct TerminalBackend;

impl TerminalBackend {
    pub fn new() -> Self {
        Self
    }

    /// Full-frame paint (row-based). Frame diff is planned for Phase 4.
    pub fn present_full(&mut self, frame: &TerminalFrame) -> Result<()> {
        let mut out = io::stdout();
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
            write!(out, "{RESET}\r\n").map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
        }

        out.flush()
            .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
        Ok(())
    }

    pub fn present_diff(&mut self, frame: &TerminalFrame, prev: &mut TerminalFrame) -> Result<()> {
        let mut out = io::stdout();
        for y in 0..frame.height {
            for x in 0..frame.width {
                let new_cell = frame.get(x, y);
                let old_cell = prev.get(x, y);
                if new_cell != old_cell {
                    if let Some(cell) = new_cell {
                        queue!(out, crossterm::cursor::MoveTo(x as u16, y as u16),)
                            .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
                        let seq = cell_sequence(cell);
                        write!(out, "{seq}").map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
                        prev.set(x, y, cell.clone());
                    }
                }
            }
        }
        out.flush()
            .map_err(|e| GlyphRndrNgnError::Terminal(e.to_string()))?;
        Ok(())
    }
}
