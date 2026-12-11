use std::collections::HashMap;
use std::path::Path;

use glyphray_core::{Result, Rgb};
use glyphray_scene::Material;

use crate::text::{for_each_statement, parse_floats, values};

pub type MaterialLibrary = HashMap<String, Material>;

/// Parse an MTL file. Only the diffuse color (`Kd`) is used; everything else keeps the
/// [`Material`] defaults.
pub fn parse_mtl(source: &str, path: &Path) -> Result<MaterialLibrary> {
    let mut library = MaterialLibrary::new();
    let mut current = None;

    for_each_statement(source, path, |keyword, arguments| {
        match keyword {
            "newmtl" => {
                library.insert(arguments.to_owned(), Material::default());
                current = Some(arguments.to_owned());
            }
            "Kd" => {
                // A single value stands for all three channels.
                let required = if values(arguments).count() == 1 { 1 } else { 3 };
                let [r, mut g, mut b] = parse_floats(arguments, required)?;
                if required == 1 {
                    (g, b) = (r, r);
                }
                let material = current
                    .as_ref()
                    .and_then(|name| library.get_mut(name))
                    .ok_or_else(|| "`Kd` before any `newmtl`".to_owned())?;
                material.base_color = Rgb::from_unit(r, g, b);
            }
            _ => {}
        }
        Ok(())
    })?;

    Ok(library)
}
