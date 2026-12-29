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
#[repr(C)]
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
/// The power station on the east coast, the field of mirrors, and the dishes that listen on the plateau.
pub const PLANT: usize = 5;
pub const SOLAR: usize = 6;
pub const ARRAY: usize = 7;
pub static PLACES: [Place; 8] = [
    Place { x: 9.5, z: 11.5, turn: 0.30, long: 1.9, wide: 0.75, soft: 1.3, high: 26.0 },
    Place { x: 1.6, z: 12.0, turn: 0.0, long: 3.6, wide: 4.2, soft: 0.9, high: 14.0 },
    Place { x: -3.4, z: -8.2, turn: -0.55, long: 1.7, wide: 0.70, soft: 1.5, high: 190.0 },
    Place { x: 5.6, z: -4.6, turn: 0.4, long: 0.28, wide: 0.28, soft: 0.9, high: 1130.0 },
    Place { x: -3.35, z: 10.9, turn: 0.10, long: 0.70, wide: 0.36, soft: 0.45, high: 4.0 },
    Place { x: 17.4, z: 4.2, turn: 0.35, long: 0.42, wide: 0.36, soft: 0.7, high: 34.0 },
    Place { x: 14.3, z: 6.6, turn: 0.0, long: 0.55, wide: 0.60, soft: 0.7, high: 52.0 },
    Place { x: 11.2, z: -13.4, turn: 0.2, long: 0.75, wide: 0.75, soft: 1.0, high: 930.0 },
];

/// The lake in the northern basin, how high it stands, and the dam that holds it.
pub const LAKE: f32 = 556.0;
/// The gorge from the lake down to the sea: its middle in kilometres, and the height of its bed.
pub static GORGE: [(f32, f32, f32); 7] = [(5.7, -11.8, 462.0), (6.65, -12.16, 455.0), (7.25, -12.98, 335.0), (7.17, -14.2, 220.0), (7.75, -15.3, 120.0), (8.4, -16.2, 30.0), (8.25, -17.4, -14.0)];
/// Roads from village to village, as stretches from one place to the next, in kilometres.
pub static ROADS: [[f32; 4]; 24] = [
    [5.7, 9.2, 8.4, 6.2], [8.4, 6.2, 11.6, 3.6], [11.6, 3.6, 13.4, 5.4], [13.4, 5.4, 16.6, 4.4], [15.1, 5.0, 15.8, 8.2], [15.8, 8.2, 13.2, 11.6],
    [13.2, 11.6, 10.2, 15.2], [10.2, 15.2, 7.4, 17.0], [7.4, 17.0, 3.6, 17.6], [3.6, 17.6, 2.05, 15.6], [3.6, 17.6, -0.8, 18.0], [2.05, 8.4, 0.4, 6.0],
    [0.4, 6.0, 5.2, 5.4], [5.2, 5.4, 8.4, 6.2], [-2.4, 9.0, -4.6, 7.0], [-4.6, 7.0, -9.8, 8.0], [-9.8, 8.0, -14.2, 10.0], [11.6, 3.6, 12.0, 0.8],
    [12.0, 0.8, 14.0, -1.9], [12.0, 0.8, 15.6, -1.2], [15.6, -1.2, 17.2, -2.6], [17.2, -2.6, 18.6, 0.6], [18.6, 0.6, 17.6, 3.6], [0.4, 6.0, -4.6, 7.0],
];
/// The way of the gorge at `t` from 0 to 6, bent smoothly through its points.
pub fn gorge(t: f32) -> (f32, f32, f32) {
    let k = if t < 0.0 { 0 } else if t > 5.999 { 5 } else { t as usize };
    let u = t - k as f32;
    let g = |i: i32| GORGE[i.max(0).min(6) as usize];
    let (a, b, c, d) = (g(k as i32 - 1), g(k as i32), g(k as i32 + 1), g(k as i32 + 2));
    let f = |a: f32, b: f32, c: f32, d: f32| b + 0.5 * u * (c - a + u * (2.0 * a - 5.0 * b + 4.0 * c - d + u * (3.0 * (b - c) + d - a)));
    (f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1), b.2 + (c.2 - b.2) * u)
}
/// The open mine in the eastern hills: its middle, how wide and how deep.
pub const MINE: (f32, f32, f32, f32) = (14.6, -3.2, 0.78, 250.0);

/// The tunnel through the mountains, from the fjord to the enemy's valley: the middle of its floor at both ends, in
/// metres. Inside it there is no ground but its own.
pub const TUBE_A: (f32, f32, f32) = (-7771.0, 76.0, -11609.0);
pub const TUBE_B: (f32, f32, f32) = (-4816.0, 193.0, -9464.0);
/// Half its width and its height, and the same for the hall in its middle, which is `HALL` metres long to each side.
pub const TUBE_W: f32 = 72.0;
pub const TUBE_H: f32 = 104.0;
pub const HALL_W: f32 = 190.0;
pub const HALL_H: f32 = 210.0;
pub const HALL: f32 = 400.0;
/// Gates half closed on the way: how far along, and what they fill, from left and below to right and above.
pub static BARS: [(f32, f32, f32, f32, f32); 5] = [(0.17, -TUBE_W, 0.0, -36.0, TUBE_H), (0.17, 36.0, 0.0, TUBE_W, TUBE_H), (0.30, -TUBE_W, 0.0, TUBE_W, 36.0), (0.70, -TUBE_W, 66.0, TUBE_W, TUBE_H), (0.83, -7.0, 0.0, 7.0, TUBE_H)];
/// How high what burns in the middle of the hall hangs.
pub const HEART: f32 = 80.0;

/// The places that a player can find, in kilometres, and from how near one has seen them.
pub static FAMOUS: [(f32, f32, f32); 16] = [
    (23.5, 7.0, 2.2), (-10.0, 17.5, 1.6), (8.5, 23.5, 1.6), (1.09, 11.97, 1.3), (17.4, 4.2, 1.3), (14.3, 6.6, 1.2), (11.2, -13.4, 1.4), (6.3, -12.1, 1.3),
    (7.3, -14.6, 0.9), (14.6, -3.2, 1.0), (-6.3, -10.5, 0.35), (-13.0, 6.5, 1.1), (-1.7, -17.3, 1.4), (-12.0, -14.8, 1.4), (-4.0, -26.0, 2.6), (12.6, 9.6, 1.4),
];
pub mod famous {
    pub const WIND: usize = 0;
    pub const RIGS: usize = 1;
    pub const PLANT: usize = 4;
    pub const SOLAR: usize = 5;
    pub const ARRAY: usize = 6;
    pub const MINE: usize = 9;
    pub const CASTLE: usize = 11;
    pub const PEAK: usize = 12;
    pub const RUIN: usize = 13;
    pub const ICE: usize = 14;
    pub const BALLOONS: usize = 15;
}
pub const MOST_ROADS: usize = 28;
pub const VILLAGES: usize = 16;
static HAMLETS: [(f32, f32); VILLAGES] = [(11.6, 3.6), (15.8, 8.2), (18.6, 0.6), (13.2, 11.6), (8.4, 6.2), (5.2, 5.4), (0.4, 6.0), (-4.6, 7.0), (-9.8, 8.0), (3.6, 17.6), (-0.8, 18.0), (7.4, 17.0), (10.2, 15.2), (17.2, -2.6), (-14.2, 10.0), (12.0, 0.8)];
static MILLS: [(f32, f32); 12] = [(1.2, 17.6), (1.7, 17.5), (2.2, 17.4), (2.7, 17.5), (3.2, 17.7), (15.6, 0.6), (15.2, 1.1), (14.8, 1.6), (14.5, 2.2), (-9.0, 8.9), (-8.4, 8.8), (-7.8, 8.7)];

/// Where things are on this island. What the missions need is in the same place on every one; the rest is not.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Chart {
    /// The number of the island. Zero is the one that comes with the game.
    pub seed: u32,
    pub nroads: u32,
    pub roads: [[f32; 4]; MOST_ROADS],
    pub places: [Place; 8],
    pub famous: [(f32, f32, f32); 16],
    pub villages: [(f32, f32); VILLAGES],
    pub mills: [(f32, f32); 12],
    /// How high the edge of the mine is.
    pub brim: f32,
    /// Where to look for a cape with a light, and which way leads inland.
    pub cape: (f32, f32, f32, f32),
    /// By how many metres the snow comes lower down, and how much of the land is desert.
    pub cold: f32,
    pub dry: f32,
    /// Not nought where this is a piece of the earth, and more the more houses it has: then nothing of the island is there, and the channel of the
    /// streams tells of towns, up to six tenths, and of water, above that.
    pub real: u32,
}
impl Chart {
    pub fn first(&mut self) {
        (self.seed, self.nroads) = (0, ROADS.len() as u32);
        self.roads[..ROADS.len()].copy_from_slice(&ROADS);
        (self.places, self.famous, self.villages, self.mills) = (PLACES, FAMOUS, HAMLETS, MILLS);
        (self.brim, self.cape) = (520.0, (15.75, 10.4, -0.03, -0.006));
        (self.cold, self.dry, self.real) = (0.0, 0.0, 0);
    }
}
