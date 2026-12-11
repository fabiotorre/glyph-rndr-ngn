//! The corridor showcase, as seen through its own camera.

use glyphray::core::Rgb;
use glyphray::raster::{CellRenderBuffer, RasterConfig, Rasterizer};
use glyphray::scene::{corridor_scene, Scene};

const WIDTH: usize = 120;
const HEIGHT: usize = 40;

fn render(scene: &Scene) -> CellRenderBuffer {
    let config = RasterConfig::default();
    let mut buffer = CellRenderBuffer::new(WIDTH, HEIGHT, config.sub_resolution, Rgb::BLACK);
    Rasterizer::new(config).render_scene(scene, WIDTH, HEIGHT, &mut buffer);
    buffer
}

#[test]
fn everything_is_where_it_belongs() {
    // Give every object a flat color that identifies it.
    let mut scene = corridor_scene();
    for (i, object) in scene.objects.iter_mut().enumerate() {
        object.material.base_color = Rgb::new(i as u8 + 1, 0, 0);
        object.material.ambient = 1.0;
        object.material.diffuse = 0.0;
    }
    scene.light.color = Rgb::new(255, 255, 255);
    let buffer = render(&scene);
    let object = |x, y| usize::from(buffer.cell(x, y).unwrap().color.r);
    let [floor, ceiling, left, right, crate_box, door] = [1, 2, 3, 4, 5, 6];

    for x in 0..WIDTH {
        assert_eq!(object(x, HEIGHT - 1), floor);
    }
    assert_eq!(object(WIDTH / 2, 0), ceiling);
    assert_eq!(object(0, HEIGHT / 2), left);
    assert_eq!(object(WIDTH - 1, HEIGHT / 2), right);

    // Mean position of an object in the frame, and how many cells it covers.
    let locate = |wanted| {
        let cells: Vec<_> = (buffer.iter())
            .filter(|(_, _, cell)| usize::from(cell.color.r) == wanted)
            .map(|(x, y, _)| (x as f32, y as f32))
            .collect();
        let count = cells.len() as f32;
        let (x, y) = cells
            .iter()
            .fold((0.0, 0.0), |sum, c| (sum.0 + c.0, sum.1 + c.1));
        (x / count, y / count, count)
    };
    // The door is straight ahead, the crate nearer, lower and to the left.
    let (door, crate_box) = (locate(door), locate(crate_box));
    assert!((door.0 - WIDTH as f32 / 2.0).abs() < 1.5, "{door:?}");
    assert!((door.1 - HEIGHT as f32 / 2.0).abs() < 4.0, "{door:?}");
    assert!((10.0..=15.0).contains(&door.2), "{door:?}");
    assert!(crate_box.0 < door.0 - 5.0, "{crate_box:?}");
    assert!(crate_box.1 > door.1, "{crate_box:?}");
    assert!((20.0..=30.0).contains(&crate_box.2), "{crate_box:?}");
}

#[test]
fn light_comes_from_above() {
    let scene = corridor_scene();
    let buffer = render(&scene);
    let brightness = |x, y, object: usize| {
        let base = scene.objects[object].material.base_color.luminance();
        buffer.cell(x, y).unwrap().color.luminance() / base
    };
    let floor = brightness(WIDTH / 2, HEIGHT - 1, 0);
    let ceiling = brightness(WIDTH / 2, 0, 1);
    let (left, right) = (
        brightness(0, HEIGHT / 2, 2),
        brightness(WIDTH - 1, HEIGHT / 2, 3),
    );
    assert!(floor > 3.0 * ceiling, "{floor} {ceiling}");
    // It shines slightly towards the right wall.
    assert!(right > left && right < floor, "{left} {right}");

    // And slightly away from the camera's side, so the door at the far end catches some of it.
    let mut ambient_only = corridor_scene();
    ambient_only.objects[5].material.diffuse = 0.0;
    let door = |scene: &Scene| {
        let buffer = render(scene);
        let cell = buffer.cell(WIDTH / 2, 18).unwrap();
        cell.color.luminance()
    };
    assert!(door(&scene) > door(&ambient_only) * 1.1);
}
