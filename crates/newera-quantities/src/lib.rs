//! Material quantities read from the drawing.
//!
//! Nothing here changes the home. A count reads the rooms, their walls and
//! what stands in and against them, and says how much to buy and how to cut
//! it, with every figure traceable to the face, the strip and the roll it
//! came from — so that a count can be checked against a tape measure, and
//! argued with.

// Strip and roll counts are tiny; cm fit in any float.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]

pub mod ceiling;
pub mod concrete;
pub mod curtains;
pub mod doors;
pub mod faces;
pub mod masonry;
pub mod paint;
pub mod skirting;
mod stock;
pub mod tiles;
pub mod wallpaper;

pub use ceiling::{
    BarPiece, CeilingEstimate, Fixture, Panel, Platform, RoomCeiling, StretchCeiling, ceilings,
    usually_ceiled,
};
pub use concrete::{
    Concrete, ConcreteEstimate, Element, Mix, Pour, RoomScreed, Screed, ScreedEstimate, concrete,
    screed,
};
pub use curtains::{
    CurtainEstimate, Curtains, DropTo, Fabric, Layer, RodAt, WindowCount, curtains,
    usually_curtained,
};
pub use doors::{DoorCount, DoorTrim, Extension, Stock, TrimEstimate, TrimPiece, door_trim};
pub use faces::{Face, Hole, HoleKind, Skipped, bearing, inner_outline, is_built_in, room_faces};
pub use masonry::{Lintel, Masonry, MasonryEstimate, UNITS, Unit, WallCount, masonry};
pub use paint::{Coat, Litres, Paint, PaintEstimate, RoomPaint, paint, usually_painted};
pub use skirting::{
    End, Joint, RoomSkirting, Run, Skirting, SkirtingEstimate, System, skirting, usually_skirted,
};
pub use tiles::{
    Bond, Laid, Layout, Start, Surface, TileEstimate, Tiles, Totals, Walls, tiles, usually_tiled,
};
pub use wallpaper::{
    Estimate, EstimateError, Piece, Strip, Wallpaper, cut_plan_csv, estimate, estimate_faces,
    usually_papered,
};
