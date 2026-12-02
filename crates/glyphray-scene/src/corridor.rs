use glam::Vec3;
use glyphray_core::Rgb;

use crate::{
    cube_mesh, Camera, DirectionalLight, Material, Mesh, Scene, SceneObject, Transform, Vertex,
};

fn axis_quad(a0: Vec3, a1: Vec3, a2: Vec3, a3: Vec3, normal: Vec3) -> Mesh {
    let vertices = vec![
        Vertex {
            position: a0,
            normal,
            uv: glam::Vec2::ZERO,
        },
        Vertex {
            position: a1,
            normal,
            uv: glam::Vec2::ZERO,
        },
        Vertex {
            position: a2,
            normal,
            uv: glam::Vec2::ZERO,
        },
        Vertex {
            position: a3,
            normal,
            uv: glam::Vec2::ZERO,
        },
    ];
    Mesh::new(vertices, vec![0, 1, 2, 0, 2, 3])
}

/// Sci-fi corridor: floor, ceiling, walls, crate, emissive door frame.
pub fn corridor_scene() -> Scene {
    let mut scene = Scene::new();
    scene.clear_color = Rgb::new(8, 10, 24);
    scene.camera = Camera {
        position: Vec3::new(0.0, 0.35, 2.2),
        target: Vec3::new(0.0, 0.2, -4.0),
        fov_y_deg: 70.0,
        ..Default::default()
    };
    scene.light = DirectionalLight {
        direction: Vec3::new(0.2, -1.0, -0.3).normalize(),
        color: Rgb::new(180, 200, 255),
        intensity: 1.0,
    };

    let wall = Material {
        base_color: Rgb::new(30, 45, 90),
        ambient: 0.2,
        diffuse: 0.7,
    };
    let floor = Material {
        base_color: Rgb::new(40, 55, 80),
        ..Default::default()
    };
    let ceiling = Material {
        base_color: Rgb::new(20, 35, 70),
        ..Default::default()
    };
    let crate_mat = Material {
        base_color: Rgb::new(160, 90, 40),
        ..Default::default()
    };
    let door_glow = Material {
        base_color: Rgb::new(255, 120, 40),
        ambient: 0.6,
        diffuse: 0.6,
    };

    let len = 8.0f32;
    let half_w = 1.2f32;
    let h = 1.2f32;

    // Floor
    scene.push_object(SceneObject {
        mesh: axis_quad(
            Vec3::new(-half_w, 0.0, 2.0),
            Vec3::new(half_w, 0.0, 2.0),
            Vec3::new(half_w, 0.0, -len),
            Vec3::new(-half_w, 0.0, -len),
            Vec3::Y,
        ),
        transform: Transform::default(),
        material: floor,
    });

    // Ceiling
    scene.push_object(SceneObject {
        mesh: axis_quad(
            Vec3::new(-half_w, h, 2.0),
            Vec3::new(half_w, h, 2.0),
            Vec3::new(half_w, h, -len),
            Vec3::new(-half_w, h, -len),
            Vec3::NEG_Y,
        ),
        transform: Transform::default(),
        material: ceiling,
    });

    // Left wall
    scene.push_object(SceneObject {
        mesh: axis_quad(
            Vec3::new(-half_w, 0.0, 2.0),
            Vec3::new(-half_w, h, 2.0),
            Vec3::new(-half_w, h, -len),
            Vec3::new(-half_w, 0.0, -len),
            Vec3::X,
        ),
        transform: Transform::default(),
        material: wall,
    });

    // Right wall
    scene.push_object(SceneObject {
        mesh: axis_quad(
            Vec3::new(half_w, 0.0, 2.0),
            Vec3::new(half_w, h, 2.0),
            Vec3::new(half_w, h, -len),
            Vec3::new(half_w, 0.0, -len),
            Vec3::NEG_X,
        ),
        transform: Transform::default(),
        material: wall,
    });

    // Crate
    scene.push_object(SceneObject {
        mesh: cube_mesh(),
        transform: Transform {
            translation: Vec3::new(-0.5, 0.25, -1.0),
            scale: Vec3::splat(0.35),
            ..Default::default()
        },
        material: crate_mat,
    });

    // Door glow quad at far end
    scene.push_object(SceneObject {
        mesh: axis_quad(
            Vec3::new(-0.4, 0.1, -len + 0.01),
            Vec3::new(0.4, 0.1, -len + 0.01),
            Vec3::new(0.4, 0.9, -len + 0.01),
            Vec3::new(-0.4, 0.9, -len + 0.01),
            Vec3::Z,
        ),
        transform: Transform::default(),
        material: door_glow,
    });

    scene
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corridor_has_geometry() {
        let scene = corridor_scene();
        assert!(scene.objects.len() >= 6);
    }
}
