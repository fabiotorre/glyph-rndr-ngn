//! Just enough of a terminal emulator to check what our output looks like on screen.

use glyphray_core::{Rgb, TerminalCell};

pub struct Screen {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<TerminalCell>,
    cursor: (usize, usize),
    pen: TerminalCell,
}

impl Screen {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![TerminalCell::blank(Rgb::new(1, 1, 1)); width * height],
            cursor: (0, 0),
            pen: TerminalCell::blank(Rgb::BLACK),
        }
    }

    /// Panics on anything that would scroll, leave the screen, or that we never mean to send.
    pub fn write(&mut self, bytes: &[u8]) {
        let text = std::str::from_utf8(bytes).unwrap();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            match c {
                '\x1b' => {
                    assert_eq!(chars.next(), Some('['));
                    let mut parameters = String::new();
                    let command = loop {
                        match chars.next().expect("unfinished sequence") {
                            c @ ('0'..='9' | ';') => parameters.push(c),
                            c => break c,
                        }
                    };
                    let numbers: Vec<usize> =
                        parameters.split(';').map(|n| n.parse().unwrap()).collect();
                    self.control(command, &numbers);
                }
                '\r' => self.cursor.0 = 0,
                '\n' => {
                    self.cursor.1 += 1;
                    assert!(self.cursor.1 < self.height, "scrolled");
                }
                glyph => {
                    let (x, y) = self.cursor;
                    assert!(x < self.width && y < self.height, "off screen: {x}, {y}");
                    self.cells[y * self.width + x] = TerminalCell {
                        glyph,
                        ..self.pen.clone()
                    };
                    self.cursor.0 += 1;
                }
            }
        }
    }

    fn control(&mut self, command: char, numbers: &[usize]) {
        let color = |n: &[usize]| Rgb::new(n[0] as u8, n[1] as u8, n[2] as u8);
        match (command, numbers) {
            ('H', [row, column]) => self.cursor = (column - 1, row - 1),
            ('m', [0]) => self.pen = TerminalCell::blank(Rgb::BLACK),
            ('m', [38, 2, rgb @ ..]) => self.pen.foreground = color(rgb),
            ('m', [48, 2, rgb @ ..]) => self.pen.background = color(rgb),
            ('m', styles) => {
                for style in styles {
                    match style {
                        1 => self.pen.attributes.bold = true,
                        2 => self.pen.attributes.dim = true,
                        _ => panic!("unexpected style {style}"),
                    }
                }
            }
            _ => panic!("unexpected sequence {numbers:?}{command}"),
        }
    }
}
