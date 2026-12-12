//! เรขาคณิตของเส้นบอกขนาด (dimension)
use super::*;

pub const DEFAULT_DIMENSION_OFFSET: f64 = 30.0;

#[derive(Debug, Clone)]
pub struct DimensionGeometry {
    pub start: Point,
    pub end: Point,
    pub dim_from: Point,
    pub dim_to: Point,
}

pub fn linear_dimension_geometry(
    start: Point,
    end: Point,
    offset: f64,
) -> Option<DimensionGeometry> {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let dist = (dx * dx + dy * dy).sqrt();

    if dist < 0.001 {
        return None;
    }

    // Perpendicular direction
    let px = -dy / dist;
    let py = dx / dist;

    Some(DimensionGeometry {
        start,
        end,
        dim_from: Point {
            x: start.x + px * offset,
            y: start.y + py * offset,
        },
        dim_to: Point {
            x: end.x + px * offset,
            y: end.y + py * offset,
        },
    })
}
