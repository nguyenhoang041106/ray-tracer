//! Colours that are not the same everywhere on a thing.

use crate::noise::turbulence;
use crate::object::Hit;
use crate::picture::Picture;
use crate::vec3::{Color, Vec3};
use std::f64::consts::PI;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum Texture {
    /// The same colour everywhere.
    Plain(Color),
    /// Cubes of two colours in turn that fill all of space. A thing shows
    /// those that it cuts through, so a floor looks like a chess board.
    Checks { one: Color, other: Color, size: f64 },
    /// Stone with thin veins, about `size` from each other.
    Marble {
        stone: Color,
        veins: Color,
        size: f64,
    },
    /// A picture. Where the shape has room for one, there are `across` of
    /// them side by side and `up` on top of each other.
    Picture {
        picture: Arc<Picture>,
        across: f64,
        up: f64,
    },
}

/// Panics if a part of the colour is not between 0 and 1.
impl From<Color> for Texture {
    fn from(color: Color) -> Texture {
        check_color(color);
        Texture::Plain(color)
    }
}

impl Texture {
    /// Panics if the size is not above 0 or a part of a colour is not between
    /// 0 and 1.
    pub fn checks(one: Color, other: Color, size: f64) -> Texture {
        check_color(one);
        check_color(other);
        check_size(size);
        Texture::Checks { one, other, size }
    }

    /// Panics if the size is not above 0 or a part of a colour is not between
    /// 0 and 1.
    pub fn marble(stone: Color, veins: Color, size: f64) -> Texture {
        check_color(stone);
        check_color(veins);
        check_size(size);
        Texture::Marble { stone, veins, size }
    }

    /// Panics if one of the numbers is not above 0.
    pub fn picture(picture: Arc<Picture>, across: f64, up: f64) -> Texture {
        check_size(across);
        check_size(up);
        Texture::Picture {
            picture,
            across,
            up,
        }
    }

    /// The colour where a ray met a thing.
    pub fn color(&self, hit: &Hit) -> Color {
        let outward = if hit.front_face {
            hit.normal
        } else {
            -hit.normal
        };
        match self {
            &Texture::Plain(color) => color,
            &Texture::Checks { one, other, size } => {
                // A little below the surface, so that rounding does not
                // decide the colour where it lies between two cubes.
                let place = hit.point / size - outward * 1e-4;
                let number = place.x.floor() + place.y.floor() + place.z.floor();
                if number.rem_euclid(2.0) == 0.0 {
                    one
                } else {
                    other
                }
            }
            &Texture::Marble { stone, veins, size } => stone.lerp(veins, vein(hit.point / size)),
            Texture::Picture {
                picture,
                across,
                up,
            } => {
                let (x, y) = hit.object.shape.picture_place(hit.point, outward);
                picture.color_at(repeated(x * across, *across), repeated(y * up, *up))
            }
        }
    }
}

/// How much of a place belongs to a vein: 1 in the middle of one. The veins
/// would be flat sheets if turbulence did not fold them.
fn vein(point: Vec3) -> f64 {
    const ACROSS: Vec3 = Vec3::new(0.6, 0.64, 0.48);
    // Away from the origin, where noise of every size is 0.
    const START: Vec3 = Vec3::new(0.37, 0.11, 0.73);
    let sheet = point.dot(ACROSS) + 1.2 * turbulence(point + START);
    (1.0 - (PI * sheet).sin().abs()).powi(3)
}

/// The place in one of many copies. The far edge of the shape belongs to the
/// last copy, not to one that would follow.
fn repeated(place: f64, count: f64) -> f64 {
    if place == count && count.fract() == 0.0 {
        1.0
    } else {
        place - place.floor()
    }
}

fn check_size(size: f64) {
    assert!(
        size > 0.0 && size.is_finite(),
        "the size or number of a texture must be above zero, not {size}"
    );
}

fn check_color(color: Color) {
    let valid = |part| (0.0..=1.0).contains(&part);
    assert!(
        valid(color.x) && valid(color.y) && valid(color.z),
        "each part of a colour must be between 0 and 1, not {color:?}"
    );
}
