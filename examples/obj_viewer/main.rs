use std::path::PathBuf;
use std::time::{Duration, Instant};

use clap::Parser;
use glam::{Quat, Vec3};
use glyphray::{
    asset::{load_obj, Aabb},
    scene::{Camera, Scene, Transform},
    terminal::{TerminalBackend, TerminalFrame, TerminalSession},
    Renderer,
};
use glyphray_core::Rgb;

#[path = "../shared.rs"]
mod shared;

use shared::{fit_to_terminal, parse_cell_aspect, render_config, EncoderArg};

#[derive(Parser)]
#[command(
    name = "glyph-rndr-ngn-obj-viewer",
    about = "Spinning OBJ model viewer"
)]
struct Args {
    /// Wavefront OBJ file to show.
    #[arg(long)]
    model: PathBuf,
    #[arg(long, value_enum, default_value_t = EncoderArg::Braille)]
    encoder: EncoderArg,
    /// Cell width vs height (typical terminal ~0.5).
    #[arg(long, default_value_t = 0.5, value_parser = parse_cell_aspect)]
    cell_aspect: f32,
}

/// Rotate the model about its center, scaled to a bounding sphere of radius 1 at the origin.
fn fit_transform(bounds: Aabb, rotation: Quat) -> Transform {
    let radius = bounds.size().length() * 0.5;
    let scale = if radius > 0.0 { radius.recip() } else { 1.0 };
    Transform {
        translation: rotation * (-bounds.center() * scale),
        rotation,
        scale: Vec3::splat(scale),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Loaded before entering the alternate screen, so errors stay visible.
    let model = load_obj(&args.model).unwrap_or_else(|err| {
        eprintln!("error: {err}");
        std::process::exit(1);
    });
    let bounds = model.bounds;

    let mut scene = Scene::new();
    scene.clear_color = Rgb::new(12, 14, 28);
    scene.camera = Camera {
        position: Vec3::new(0.0, 0.4, 2.6),
        target: Vec3::ZERO,
        fov_y_deg: 55.0,
        ..Default::default()
    };
    scene.light.direction = Vec3::new(0.3, -0.9, -0.2).normalize();
    model.add_to_scene(&mut scene, fit_transform(bounds, Quat::IDENTITY));

    let mut session = TerminalSession::enter()?;
    let (width, height) = session.cell_size();

    let config = render_config(args.encoder, args.cell_aspect);
    let cell_aspect = config.cell_aspect;
    let mut renderer = Renderer::new(width, height, config);
    let mut backend = TerminalBackend::new();
    let mut frame = TerminalFrame::new(width, height, scene.clear_color);
    let start = Instant::now();

    loop {
        if session.poll_quit()? {
            break;
        }
        fit_to_terminal(&session, &mut renderer, &mut frame);
        // Somewhat larger than the model, to leave a margin.
        scene
            .camera
            .fit_sphere(1.2, frame.width, frame.height, cell_aspect);

        let t = start.elapsed().as_secs_f32();
        let rotation = Quat::from_rotation_y(t * 0.8) * Quat::from_rotation_x(t * 0.35);
        let transform = fit_transform(bounds, rotation);
        for object in &mut scene.objects {
            object.transform = transform;
        }

        renderer.render(&scene, &mut frame)?;
        session.present(&mut backend, &frame)?;

        std::thread::sleep(Duration::from_millis(33));
    }

    Ok(())
}
