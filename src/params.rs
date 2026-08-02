use std::sync::{Arc, RwLock};

use nice_plug::prelude::*;
use nice_plug::editor::dpi::LogicalSize;
use nice_plug_iced::WindowState;

use crate::curve::{CurvePoint, default_phase_curve, default_mix_curve};
use crate::consts::{
    BLOCK_SIZE_LOG2_DEFAULT, BLOCK_SIZE_LOG2_MAX, BLOCK_SIZE_LOG2_MIN,
    OVERLAP_LOG2_DEFAULT, OVERLAP_LOG2_MAX, OVERLAP_LOG2_MIN,
    SAMPLING_FACTOR_LOG2_DEFAULT, SAMPLING_FACTOR_LOG2_MAX, SAMPLING_FACTOR_LOG2_MIN,
    PHASE_MIX_DEFAULT, PHASE_MIX_MAX, PHASE_MIX_MIN,
    ORIGINAL_PHASE_MIX_DEFAULT, ORIGINAL_PHASE_MIX_MAX, ORIGINAL_PHASE_MIX_MIN,
    WINDOW_HEIGHT, WINDOW_WIDTH,
};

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

    #[id = "curve_version"]
    pub curve_version: IntParam,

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
                BLOCK_SIZE_LOG2_DEFAULT,
                IntRange::Linear { min: BLOCK_SIZE_LOG2_MIN, max: BLOCK_SIZE_LOG2_MAX },
            ),
            overlap_log2: IntParam::new(
                "overlap [log2]",
                OVERLAP_LOG2_DEFAULT,
                IntRange::Linear { min: OVERLAP_LOG2_MIN, max: OVERLAP_LOG2_MAX },
            ),
            sampling_factor_log2: IntParam::new(
                "sampling factor [log2]",
                SAMPLING_FACTOR_LOG2_DEFAULT,
                IntRange::Linear { min: SAMPLING_FACTOR_LOG2_MIN, max: SAMPLING_FACTOR_LOG2_MAX },
            ),
            phase_mix: FloatParam::new("phase mix", PHASE_MIX_DEFAULT, FloatRange::Linear { min: PHASE_MIX_MIN, max: PHASE_MIX_MAX })
                .with_smoother(SmoothingStyle::Linear(2.0)),
            original_phase_mix: FloatParam::new(
                "original phase mix",
                ORIGINAL_PHASE_MIX_DEFAULT,
                FloatRange::Linear { min: ORIGINAL_PHASE_MIX_MIN, max: ORIGINAL_PHASE_MIX_MAX },
            )
            .with_smoother(SmoothingStyle::Linear(2.0)),
            curve_version: IntParam::new("curve version", 0, IntRange::Linear { min: 0, max: i32::MAX })
                .hide(),
            phase_curve: RwLock::new(default_phase_curve()),
            mix_curve: RwLock::new(default_mix_curve()),
            window_state: WindowState::from_size(LogicalSize::new(WINDOW_WIDTH, WINDOW_HEIGHT)),
        }
    }
}

