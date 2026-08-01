use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Curve state
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub(crate) struct CurvePoint {
    pub(crate) x: f32,
    pub(crate) y: f32,
}

pub(crate) fn default_phase_curve() -> Vec<CurvePoint> {
    vec![
        CurvePoint { x: 0.0, y: 0.5 },
        CurvePoint { x: 1.0, y: 0.5 },
    ]
}

pub(crate) fn default_mix_curve() -> Vec<CurvePoint> {
    vec![
        CurvePoint { x: 0.0, y: 0.0 },
        CurvePoint { x: 1.0, y: 0.0 },
    ]
}

/// Linear interpolation lookup; returns 0 for empty, clamped at edges.
pub(crate) fn lookup_curve(points: &[CurvePoint], x: f32) -> f32 {
    if points.is_empty() {
        return 0.0;
    }
    if points.len() == 1 {
        return points[0].y;
    }
    let idx = points.partition_point(|p| p.x < x);
    if idx == 0 {
        return points[0].y;
    }
    if idx >= points.len() {
        return points[points.len() - 1].y;
    }
    let p0 = &points[idx - 1];
    let p1 = &points[idx];
    if (p1.x - p0.x).abs() < 1e-10 {
        return p0.y;
    }
    let t = (x - p0.x) / (p1.x - p0.x);
    p0.y + t * (p1.y - p0.y)
}
