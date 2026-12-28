//! Screens do not show twice the light for twice the number. The sRGB
//! standard says which number stands for which amount of light.

use std::sync::LazyLock;

/// The number for an amount of light. More than 1 can not be shown.
pub fn from_light(light: f64) -> u8 {
    let light = light.clamp(0.0, 1.0);
    let encoded = if light <= 0.003_130_8 {
        12.92 * light
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round() as u8
}

/// The amount of light that a number stands for.
pub fn to_light(number: u8) -> f64 {
    static TABLE: LazyLock<[f64; 256]> = LazyLock::new(|| {
        std::array::from_fn(|number| {
            let encoded = number as f64 / 255.0;
            if encoded <= 0.04045 {
                encoded / 12.92
            } else {
                ((encoded + 0.055) / 1.055).powf(2.4)
            }
        })
    });
    TABLE[number as usize]
}
