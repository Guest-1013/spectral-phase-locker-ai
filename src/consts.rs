// ---------------------------------------------------------------------------
// UI constants — central font size definitions
// ---------------------------------------------------------------------------

/// Slider label and value text size (px)
pub(crate) const SLIDER_TEXT_SIZE: f32 = 24.0;

/// Canvas title label size (px)
pub(crate) const CANVAS_TITLE_SIZE: f32 = 24.0;

/// X-axis label size — "0 Hz" and "Nyquist" (px)
pub(crate) const AXIS_LABEL_SIZE: f32 = 22.0;

/// Plugin title size (px)
pub(crate) const TITLE_SIZE: f32 = 36.0;

/// Usage description text size (px)
pub(crate) const DESCRIPTION_SIZE: f32 = 18.0;

use nice_plug_iced::iced::Color;

// ── Parameter ranges & defaults ──
pub(crate) const BLOCK_SIZE_LOG2_MIN: i32 = 2;
pub(crate) const BLOCK_SIZE_LOG2_MAX: i32 = 16;
pub(crate) const BLOCK_SIZE_LOG2_DEFAULT: i32 = 10;
pub(crate) const OVERLAP_LOG2_MIN: i32 = 0;
pub(crate) const OVERLAP_LOG2_MAX: i32 = 2;
pub(crate) const OVERLAP_LOG2_DEFAULT: i32 = 0;
pub(crate) const SAMPLING_FACTOR_LOG2_MIN: i32 = -5;
pub(crate) const SAMPLING_FACTOR_LOG2_MAX: i32 = 2;
pub(crate) const SAMPLING_FACTOR_LOG2_DEFAULT: i32 = 0;
pub(crate) const PHASE_MIX_MIN: f32 = 0.0;
pub(crate) const PHASE_MIX_MAX: f32 = 1.0;
pub(crate) const PHASE_MIX_DEFAULT: f32 = 1.0;
pub(crate) const ORIGINAL_PHASE_MIX_MIN: f32 = 0.0;
pub(crate) const ORIGINAL_PHASE_MIX_MAX: f32 = 1.0;
pub(crate) const ORIGINAL_PHASE_MIX_DEFAULT: f32 = 0.0;

// ── DSP ──
pub(crate) const AMPLITUDE_FLOOR: f32 = 1e-10;
pub(crate) const SAMPLING_BASE: f32 = 2.0;

// ── Window ──
pub(crate) const WINDOW_WIDTH: f32 = 850.0;
pub(crate) const WINDOW_HEIGHT: f32 = 960.0;

// ── Canvas geometry ──
pub(crate) const CANVAS_MARGIN: f32 = 40.0;
pub(crate) const CANVAS_HIT_RADIUS: f32 = 12.0;
pub(crate) const CANVAS_MIN_POINT_GAP: f32 = 0.001;
pub(crate) const CANVAS_HANDLE_RADIUS: f32 = 6.0;
pub(crate) const CANVAS_CURVE_WIDTH: f32 = 2.0;
pub(crate) const CANVAS_GRID_WIDTH: f32 = 1.0;
pub(crate) const CANVAS_NYQUIST_OFFSET: f32 = 75.0;
pub(crate) const CANVAS_HEIGHT: f32 = 280.0;

// ── Canvas colors ──
pub(crate) const CANVAS_BG: Color = Color { r: 0.12, g: 0.12, b: 0.14, a: 1.0 };
pub(crate) const CANVAS_GRID: Color = Color { r: 0.25, g: 0.25, b: 0.3, a: 0.5 };
pub(crate) const CANVAS_CENTER_LINE: Color = Color { r: 0.5, g: 0.5, b: 0.5, a: 0.6 };
pub(crate) const CANVAS_CURVE: Color = Color { r: 0.3, g: 0.7, b: 1.0, a: 1.0 };
pub(crate) const CANVAS_HANDLE: Color = Color { r: 1.0, g: 0.9, b: 0.3, a: 1.0 };
pub(crate) const CANVAS_LABEL: Color = Color { r: 0.8, g: 0.8, b: 0.8, a: 0.8 };
pub(crate) const CANVAS_AXIS_LABEL: Color = Color { r: 0.6, g: 0.6, b: 0.6, a: 0.8 };

// ── GUI layout ──
pub(crate) const SLIDER_ROW_SPACING: f32 = 10.0;
pub(crate) const SLIDER_COLUMN_SPACING: f32 = 8.0;
pub(crate) const CONTENT_SPACING: f32 = 10.0;
pub(crate) const DESCRIPTION_SPACING: f32 = 4.0;
pub(crate) const CONTENT_PADDING_V: f32 = 10.0;
pub(crate) const CONTENT_PADDING_H: f32 = 25.0;
pub(crate) const GUI_BG: Color = Color { r: 0.22, g: 0.22, b: 0.24, a: 1.0 };
pub(crate) const DESCRIPTION_TEXT_CLR: Color = Color { r: 0.6, g: 0.6, b: 0.6, a: 1.0 };
