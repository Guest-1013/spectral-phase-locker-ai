use crate::curve::CurvePoint;

/// Empty shared state for the editor (required by nice-plug-iced).
pub(crate) struct GuiSharedState;

/// Messages sent from the GUI to the update loop.
#[derive(Debug, Clone)]
pub(crate) enum Message {
    Poll,
    SetBlockSize(i32),
    SetOverlap(i32),
    SetSamplingFactor(i32),
    SetPhaseMix(f32),
    SetOriginalPhaseMix(f32),
    PhaseCurveChanged(Vec<CurvePoint>),
    MixCurveChanged(Vec<CurvePoint>),
}
