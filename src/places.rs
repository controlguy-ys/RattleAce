//! Where things are on the map. Kilometres; x to the east and z to the south.

/// The size of a cell of the land in metres.
pub const CELL: f32 = 24.0;
/// Heights are kept in 16 bits, from `-LOW` up to `HIGH - LOW` metres.
pub const LOW: f32 = 300.0;
pub const HIGH: f32 = 3700.0;

/// Streets lie every so many metres, in both directions. Every fourth is an avenue and every eighth a boulevard.
pub const BLOCK: f32 = 128.0;
/// The river through the city: half its width in metres, and between where it runs, in kilometres.
pub const RIVER: f32 = 115.0;
pub const MOUTH: f32 = -4.4;
pub const SPRING: f32 = 7.6;
/// Its middle north to south, in kilometres, and how much that changes to the east. The caller brings the sines and
/// cosines of the two angles, since the card has its own.
#[inline(always)]
pub fn bends(x: f32) -> (f32, f32) {
    (x * 0.62 + 0.5, x * 1.37 + 2.0)
}
#[inline(always)]
pub fn river(s1: f32, s2: f32, c1: f32, c2: f32) -> (f32, f32) {
    (12.05 + 0.38 * s1 + 0.15 * s2, 0.2356 * c1 + 0.2055 * c2)
}

#[derive(Clone, Copy)]
pub struct Place {
    pub x: f32,
    pub z: f32,
    /// The way it points, clockwise from north.
    pub turn: f32,
    pub long: f32,
    pub wide: f32,
    pub soft: f32,
    pub high: f32,
}
pub const BAY: (f32, f32) = (-7.0, 13.0);
/// The home airfield, the city, the enemy's airfield, the radar station and the harbor.
pub const HOME: usize = 0;
pub const CITY: usize = 1;
pub const BASE: usize = 2;
pub const RADAR: usize = 3;
pub const PORT: usize = 4;
pub static PLACES: [Place; 5] = [
    Place { x: 9.5, z: 11.5, turn: 0.30, long: 1.9, wide: 0.75, soft: 1.3, high: 26.0 },
    Place { x: 1.6, z: 12.0, turn: 0.0, long: 3.6, wide: 4.2, soft: 0.9, high: 14.0 },
    Place { x: -3.4, z: -8.2, turn: -0.55, long: 1.7, wide: 0.70, soft: 1.5, high: 190.0 },
    Place { x: 5.6, z: -4.6, turn: 0.4, long: 0.28, wide: 0.28, soft: 0.9, high: 1130.0 },
    Place { x: -3.35, z: 10.9, turn: 0.10, long: 0.70, wide: 0.36, soft: 0.45, high: 4.0 },
];
