mod code_ranges;
mod color;
mod latex_selection;
mod paint;
mod quad;
mod rect;
mod vector2;

pub use code_ranges::*;
pub use color::*;
pub use latex_selection::*;
pub use paint::*;
pub use quad::*;
pub use rect::*;
pub use vector2::*;

/// Three-dimensional vector used by scene geometry and transforms.
pub type Vector3 = glam::Vec3;
/// Unit quaternion used by three-dimensional rotations.
pub type Quaternion = glam::Quat;
/// Creates a three-dimensional vector.
pub const fn vec3(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

fn lerp_weighted_sets<T: Clone + PartialEq>(
    from: &[(Vec<T>, f32)],
    to: &[(Vec<T>, f32)],
    progress: f32,
) -> Vec<(Vec<T>, f32)> {
    let progress = progress.clamp(0.0, 1.0);
    let mut layers: Vec<(Vec<T>, f32)> = Vec::new();

    for (source, factor) in [(from, 1.0 - progress), (to, progress)] {
        for (set, weight) in source {
            let weight = weight * factor;

            if weight <= 0.0 {
                continue;
            }

            if let Some((_, existing)) = layers.iter_mut().find(|(entry, _)| entry == set) {
                *existing += weight;
            } else {
                layers.push((set.clone(), weight));
            }
        }
    }

    layers
}
