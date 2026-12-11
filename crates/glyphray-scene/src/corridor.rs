use glam::Vec3;
use glyphray_core::Rgb;

use crate::mesh::quad;
use crate::{cube_mesh, Camera, DirectionalLight, Material, Scene, SceneObject, Transform};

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
        specular: 0.08,
        shininess: 24.0,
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
    // The brightest accent in the scene, so it also gets the strongest, tightest highlight.
    let door_glow = Material {
        base_color: Rgb::new(255, 120, 40),
        ambient: 0.6,
        diffuse: 0.6,
        specular: 0.25,
        shininess: 48.0,
    };

    let len = 8.0f32;
    let half_w = 1.2f32;
    let h = 1.2f32;

    // Floor
    scene.push_object(SceneObject {
        mesh: quad(
            [
                Vec3::new(-half_w, 0.0, 2.0),
                Vec3::new(half_w, 0.0, 2.0),
                Vec3::new(half_w, 0.0, -len),
                Vec3::new(-half_w, 0.0, -len),
            ],
            Vec3::Y,
        ),
        transform: Transform::default(),
        material: floor,
    });

    // Ceiling
    scene.push_object(SceneObject {
        mesh: quad(
            [
                Vec3::new(-half_w, h, -len),
                Vec3::new(half_w, h, -len),
                Vec3::new(half_w, h, 2.0),
                Vec3::new(-half_w, h, 2.0),
            ],
            Vec3::NEG_Y,
        ),
        transform: Transform::default(),
        material: ceiling,
    });

    // Left wall
    scene.push_object(SceneObject {
        mesh: quad(
            [
                Vec3::new(-half_w, 0.0, -len),
                Vec3::new(-half_w, h, -len),
                Vec3::new(-half_w, h, 2.0),
                Vec3::new(-half_w, 0.0, 2.0),
            ],
            Vec3::X,
        ),
        transform: Transform::default(),
        material: wall,
    });

    // Right wall
    scene.push_object(SceneObject {
        mesh: quad(
            [
                Vec3::new(half_w, 0.0, 2.0),
                Vec3::new(half_w, h, 2.0),
                Vec3::new(half_w, h, -len),
                Vec3::new(half_w, 0.0, -len),
            ],
            Vec3::NEG_X,
        ),
        transform: Transform::default(),
        material: wall,
    });

    // Crate
    scene.push_object(SceneObject {
        mesh: cube_mesh(),
        transform: Transform {
            translation: Vec3::new(-0.5, 0.175, -1.0),
            scale: Vec3::splat(0.35),
            ..Default::default()
        },
        material: crate_mat,
    });

    // Door glow quad at far end
    scene.push_object(SceneObject {
        mesh: quad(
            [
                Vec3::new(-0.4, 0.1, -len + 0.01),
                Vec3::new(0.4, 0.1, -len + 0.01),
                Vec3::new(0.4, 0.9, -len + 0.01),
                Vec3::new(-0.4, 0.9, -len + 0.01),
            ],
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

    #[test]
    fn surfaces_have_their_own_colors() {
        let scene = corridor_scene();
        let default = Material::default().base_color;
        // The two side walls share a material.
        let mut colors: Vec<_> = scene
            .objects
            .iter()
            .map(|o| o.material.base_color.to_string())
            .collect();
        assert!(!colors.contains(&default.to_string()));
        colors.sort();
        colors.dedup();
        assert_eq!(colors.len(), scene.objects.len() - 1);
    }

    #[test]
    fn uvs_cover_each_surface() {
        for object in &corridor_scene().objects {
            object.mesh.assert_quad_uvs();
        }
    }

    #[test]
    fn everything_is_inside_and_the_crate_stands_on_the_floor() {
        let mut crate_bottom = f32::INFINITY;
        for object in &corridor_scene().objects {
            let matrix = object.transform.matrix();
            for vertex in &object.mesh.vertices {
                let p = matrix.transform_point3(vertex.position);
                assert!((-8.0..=2.0).contains(&p.z), "{p}");
                assert!(p.x.abs() <= 1.2 && (-1e-6..=1.2).contains(&p.y), "{p}");
                if object.mesh.vertices.len() == 24 {
                    crate_bottom = crate_bottom.min(p.y);
                }
            }
        }
        assert!(crate_bottom.abs() < 1e-6);
    }

    #[test]
    fn winding_matches_normals() {
        for (i, object) in corridor_scene().objects.iter().enumerate() {
            assert!(object.mesh.winding_matches_normals(), "object {i}");
        }
    }
}
