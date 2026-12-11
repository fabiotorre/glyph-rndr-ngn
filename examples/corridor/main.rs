use std::time::{Duration, Instant};

use clap::Parser;
use glam::Vec3;
use glyphray::{
    scene::corridor_scene,
    terminal::{TerminalBackend, TerminalFrame, TerminalSession},
    Renderer,
};
use glyphray_core::Rgb;

#[path = "../shared.rs"]
mod shared;

use shared::{fit_to_terminal, parse_cell_aspect, render_config, EncoderArg};

#[derive(Parser)]
#[command(name = "glyph-rndr-ngn-corridor", about = "Static corridor showcase")]
struct Args {
    #[arg(long, value_enum, default_value_t = EncoderArg::Braille)]
    encoder: EncoderArg,
    #[arg(long, default_value_t = 0.5, value_parser = parse_cell_aspect)]
    cell_aspect: f32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let mut session = TerminalSession::enter()?;
    let (width, height) = session.cell_size();

    let config = render_config(args.encoder, args.cell_aspect);
    let mut renderer = Renderer::new(width, height, config);
    let mut backend = TerminalBackend::new();
    let mut frame = TerminalFrame::new(width, height, Rgb::new(8, 10, 24));

    let mut scene = corridor_scene();
    let start = Instant::now();

    loop {
        if session.poll_quit()? {
            break;
        }
        fit_to_terminal(&session, &mut renderer, &mut frame);

        let t = start.elapsed().as_secs_f32();
        scene.camera.position.x = (t * 0.2).sin() * 0.15;
        scene.camera.target = Vec3::new(0.0, 0.25, -4.0);

        renderer.render(&scene, &mut frame)?;
        session.present(&mut backend, &frame)?;

        std::thread::sleep(Duration::from_millis(50));
    }

    Ok(())
}
