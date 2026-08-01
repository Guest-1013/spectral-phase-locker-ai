use std::sync::{Arc, RwLock};

use nice_plug::prelude::*;
use nice_plug::editor::dpi::LogicalSize;
use nice_plug_iced::WindowState;

use crate::curve::{CurvePoint, default_phase_curve, default_mix_curve};

// ---------------------------------------------------------------------------
// Parameters
// ---------------------------------------------------------------------------

#[derive(Params)]
pub(crate) struct SpectralPhaseLockerParams {
    #[id = "block_size"]
    pub block_size_log2: IntParam,

    #[id = "overlap"]
    pub overlap_log2: IntParam,

    #[id = "sampling_factor"]
    pub sampling_factor_log2: IntParam,

    #[id = "phase_mix"]
    pub phase_mix: FloatParam,

    #[id = "original_phase_mix"]
    pub original_phase_mix: FloatParam,

    #[persist = "phase_curve"]
    pub phase_curve: RwLock<Vec<CurvePoint>>,

    #[persist = "mix_curve"]
    pub mix_curve: RwLock<Vec<CurvePoint>>,

    #[persist = "window-state"]
    pub window_state: Arc<WindowState>,
}

impl Default for SpectralPhaseLockerParams {
    fn default() -> Self {
        Self {
            block_size_log2: IntParam::new(
                "block size [log2]",
                10,
                IntRange::Linear { min: 2, max: 16 },
            ),
            overlap_log2: IntParam::new(
                "overlap [log2]",
                0,
                IntRange::Linear { min: 0, max: 2 },
            ),
            sampling_factor_log2: IntParam::new(
                "sampling factor [log2]",
                0,
                IntRange::Linear { min: -5, max: 2 },
            ),
            phase_mix: FloatParam::new("phase mix", 1.0, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_smoother(SmoothingStyle::Linear(2.0)),
            original_phase_mix: FloatParam::new(
                "original phase mix",
                0.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(2.0)),
            phase_curve: RwLock::new(default_phase_curve()),
            mix_curve: RwLock::new(default_mix_curve()),
            window_state: WindowState::from_size(LogicalSize::new(850.0, 960.0)),
        }
    }
}

// ---------------------------------------------------------------------------
// GUI shared state
// ---------------------------------------------------------------------------

pub(crate) struct GuiSharedState;

// ---------------------------------------------------------------------------
// GUI messages
// ---------------------------------------------------------------------------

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
