use std::time::{Duration, Instant};

use clap::Parser;
use glam::{Quat, Vec3};
use glyphray::{
    scene::{cube_face_quad, Material, Scene, SceneObject, Transform},
    terminal::{TerminalBackend, TerminalFrame, TerminalSession},
    Renderer,
};
use glyphray_core::Rgb;

#[path = "../shared.rs"]
mod shared;

use shared::{fit_to_terminal, parse_cell_aspect, render_config, EncoderArg};

#[derive(Parser)]
#[command(name = "glyph-rndr-ngn-cube", about = "Rotating colored cube demo")]
struct Args {
    #[arg(long, value_enum, default_value_t = EncoderArg::Braille)]
    encoder: EncoderArg,
    /// Cell width vs height (typical terminal ~0.5).
    #[arg(long, default_value_t = 0.5, value_parser = parse_cell_aspect)]
    cell_aspect: f32,
}

fn face_materials() -> [Material; 6] {
    // A touch of specular on every face, so the rotating cube shows moving highlights.
    let specular = 0.35;
    let shininess = 48.0;
    [
        Material {
            base_color: Rgb::new(220, 80, 80),
            specular,
            shininess,
            ..Default::default()
        },
        Material {
            base_color: Rgb::new(80, 200, 120),
            specular,
            shininess,
            ..Default::default()
        },
        Material {
            base_color: Rgb::new(90, 140, 240),
            specular,
            shininess,
            ..Default::default()
        },
        Material {
            base_color: Rgb::new(240, 200, 90),
            specular,
            shininess,
            ..Default::default()
        },
        Material {
            base_color: Rgb::new(200, 100, 220),
            specular,
            shininess,
            ..Default::default()
        },
        Material {
            base_color: Rgb::new(100, 220, 220),
            specular,
            shininess,
            ..Default::default()
        },
    ]
}

fn colored_cube_scene() -> Scene {
    let normals = [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
    ];
    let materials = face_materials();
    let mut scene = glyphray::scene::Scene::new();
    scene.clear_color = Rgb::new(12, 14, 28);
    scene.camera = glyphray::scene::Camera {
        position: Vec3::new(0.0, 0.4, 2.6),
        target: Vec3::ZERO,
        fov_y_deg: 55.0,
        ..Default::default()
    };
    scene.light.direction = Vec3::new(0.3, -0.9, -0.2).normalize();

    for (n, mat) in normals.into_iter().zip(materials) {
        scene.push_object(SceneObject {
            mesh: cube_face_quad(n),
            transform: Transform::default(),
            material: mat,
        });
    }
    scene
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let mut session = TerminalSession::enter()?;
    let (width, height) = session.cell_size();

    let config = render_config(args.encoder, args.cell_aspect);
    let cell_aspect = config.cell_aspect;
    let mut renderer = Renderer::new(width, height, config);
    let mut backend = TerminalBackend::new();
    let mut frame = TerminalFrame::new(width, height, Rgb::new(12, 14, 28));

    let mut scene = colored_cube_scene();
    let start = Instant::now();

    loop {
        if session.poll_quit()? {
            break;
        }
        fit_to_terminal(&session, &mut renderer, &mut frame);
        // Somewhat larger than the cube, to leave a margin.
        scene
            .camera
            .fit_sphere(1.2, frame.width, frame.height, cell_aspect);

        let t = start.elapsed().as_secs_f32();
        let rot = Quat::from_rotation_y(t * 0.8) * Quat::from_rotation_x(t * 0.35);

        for obj in &mut scene.objects {
            obj.transform.rotation = rot;
        }

        renderer.render(&scene, &mut frame)?;
        session.present(&mut backend, &frame)?;

        std::thread::sleep(Duration::from_millis(33));
    }

    Ok(())
}
