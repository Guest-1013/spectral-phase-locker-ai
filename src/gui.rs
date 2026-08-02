use crate::curve::CurvePoint;
use crate::messages::Message;
use crate::params::SpectralPhaseLockerParams;
use crate::canvas::CurveCanvas;
use crate::consts::{
    BLOCK_SIZE_LOG2_MAX, BLOCK_SIZE_LOG2_MIN,
    DESCRIPTION_SIZE, SLIDER_TEXT_SIZE, TITLE_SIZE,
    OVERLAP_LOG2_MAX, OVERLAP_LOG2_MIN,
    SAMPLING_FACTOR_LOG2_MAX, SAMPLING_FACTOR_LOG2_MIN,
    PHASE_MIX_MAX, PHASE_MIX_MIN,
    ORIGINAL_PHASE_MIX_MAX, ORIGINAL_PHASE_MIX_MIN,
    SLIDER_ROW_SPACING, SLIDER_COLUMN_SPACING, CONTENT_SPACING,
    DESCRIPTION_SPACING, DESCRIPTION_TEXT_CLR,
    CONTENT_PADDING_H, CONTENT_PADDING_V,
    CANVAS_HEIGHT, GUI_BG,
};

use nice_plug_iced::NiceGuiContext;
use nice_plug_iced::iced::{
    self,
    widget::{column, container, row, slider, text, Canvas},
    Background, Color, Task, Length,
};

// ---------------------------------------------------------------------------
// GUI
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub(crate) struct ParamValues {
    pub(crate) block_size_log2: i32,
    pub(crate) overlap_log2: i32,
    pub(crate) sampling_factor_log2: i32,
    pub(crate) phase_mix: f32,
    pub(crate) original_phase_mix: f32,
}

pub(crate) struct SpectralPhaseLockerGui {
    params: std::sync::Arc<SpectralPhaseLockerParams>,
    nice_ctx: NiceGuiContext,
    phase_curve: Vec<CurvePoint>,
    mix_curve: Vec<CurvePoint>,
    param_values: ParamValues,
    curve_version_counter: i32,
}

impl SpectralPhaseLockerGui {
    pub(crate) fn new(params: std::sync::Arc<SpectralPhaseLockerParams>, nice_ctx: NiceGuiContext) -> Self {
        let phase_curve = params.phase_curve.read().unwrap_or_else(|e| e.into_inner()).clone();
        let mix_curve = params.mix_curve.read().unwrap_or_else(|e| e.into_inner()).clone();

        Self {
            params,
            nice_ctx,
            phase_curve,
            mix_curve,
            param_values: ParamValues {
                block_size_log2: 10,
                overlap_log2: 0,
                sampling_factor_log2: 0,
                phase_mix: 1.0,
                original_phase_mix: 0.0,
            },
            curve_version_counter: 0,
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Poll => {
                let params = &self.params;
                self.param_values = ParamValues {
                    block_size_log2: params.block_size_log2.value(),
                    overlap_log2: params.overlap_log2.value(),
                    sampling_factor_log2: params.sampling_factor_log2.value(),
                    phase_mix: params.phase_mix.value(),
                    original_phase_mix: params.original_phase_mix.value(),
                };
                Task::none()
            }
            Message::SetBlockSize(v) => {
                self.param_values.block_size_log2 = v;
                let setter = self.nice_ctx.param_setter();
                let norm = (v as f32 - BLOCK_SIZE_LOG2_MIN as f32) / (BLOCK_SIZE_LOG2_MAX - BLOCK_SIZE_LOG2_MIN) as f32;
                setter.begin_set_parameter(&self.params.block_size_log2);
                setter.set_parameter_normalized(&self.params.block_size_log2, norm);
                setter.end_set_parameter(&self.params.block_size_log2);
                Task::none()
            }
            Message::SetOverlap(v) => {
                self.param_values.overlap_log2 = v;
                let setter = self.nice_ctx.param_setter();
                let norm = v as f32 / OVERLAP_LOG2_MAX as f32;
                setter.begin_set_parameter(&self.params.overlap_log2);
                setter.set_parameter_normalized(&self.params.overlap_log2, norm);
                setter.end_set_parameter(&self.params.overlap_log2);
                Task::none()
            }
            Message::SetSamplingFactor(v) => {
                self.param_values.sampling_factor_log2 = v;
                let setter = self.nice_ctx.param_setter();
                let norm = (v as f32 - SAMPLING_FACTOR_LOG2_MIN as f32) / (SAMPLING_FACTOR_LOG2_MAX - SAMPLING_FACTOR_LOG2_MIN) as f32;
                setter.begin_set_parameter(&self.params.sampling_factor_log2);
                setter.set_parameter_normalized(&self.params.sampling_factor_log2, norm);
                setter.end_set_parameter(&self.params.sampling_factor_log2);
                Task::none()
            }
            Message::SetPhaseMix(v) => {
                self.param_values.phase_mix = v;
                let setter = self.nice_ctx.param_setter();
                setter.begin_set_parameter(&self.params.phase_mix);
                setter.set_parameter_normalized(&self.params.phase_mix, v);
                setter.end_set_parameter(&self.params.phase_mix);
                Task::none()
            }
            Message::SetOriginalPhaseMix(v) => {
                self.param_values.original_phase_mix = v;
                let setter = self.nice_ctx.param_setter();
                setter.begin_set_parameter(&self.params.original_phase_mix);
                setter.set_parameter_normalized(&self.params.original_phase_mix, v);
                setter.end_set_parameter(&self.params.original_phase_mix);
                Task::none()
            }
            Message::PhaseCurveChanged(points) => {
                self.phase_curve = points.clone();
                if let Ok(mut curve) = self.params.phase_curve.write() {
                    *curve = points;
                }

                // Bump curve version to notify the host that persistent state changed
                self.curve_version_counter = self.curve_version_counter.wrapping_add(1);
                let setter = self.nice_ctx.param_setter();
                setter.begin_set_parameter(&self.params.curve_version);
                setter.set_parameter_normalized(&self.params.curve_version, self.curve_version_counter as f32 / i32::MAX as f32);
                setter.end_set_parameter(&self.params.curve_version);
                Task::none()
            }
            Message::MixCurveChanged(points) => {
                self.mix_curve = points.clone();
                if let Ok(mut curve) = self.params.mix_curve.write() {
                    *curve = points;
                }

                // Bump curve version to notify the host that persistent state changed
                self.curve_version_counter = self.curve_version_counter.wrapping_add(1);
                let setter = self.nice_ctx.param_setter();
                setter.begin_set_parameter(&self.params.curve_version);
                setter.set_parameter_normalized(&self.params.curve_version, self.curve_version_counter as f32 / i32::MAX as f32);
                setter.end_set_parameter(&self.params.curve_version);
                Task::none()
            }
        }
    }

    pub(crate) fn view(&self) -> iced::Element<'_, Message> {
        let params = &self.param_values;


        let title = text("spectral phase locker")
            .size(TITLE_SIZE)
            .color(Color::WHITE);
        let controls_row1 = row![
            param_slider("block size [log2]", params.block_size_log2 as f32, BLOCK_SIZE_LOG2_MIN as f32, BLOCK_SIZE_LOG2_MAX as f32, 1.0, |v| Message::SetBlockSize(v as i32)),
            param_slider("overlap [log2]", params.overlap_log2 as f32, OVERLAP_LOG2_MIN as f32, OVERLAP_LOG2_MAX as f32, 1.0, |v| Message::SetOverlap(v as i32)),
            param_slider("sampling factor [log2]", params.sampling_factor_log2 as f32, SAMPLING_FACTOR_LOG2_MIN as f32, SAMPLING_FACTOR_LOG2_MAX as f32, 1.0, |v| Message::SetSamplingFactor(v as i32)),
        ]
        .spacing(SLIDER_ROW_SPACING);

        let controls_row2 = row![
            param_slider("phase mix", params.phase_mix, PHASE_MIX_MIN, PHASE_MIX_MAX, 0.01, Message::SetPhaseMix),
            param_slider("original phase mix", params.original_phase_mix, ORIGINAL_PHASE_MIX_MIN, ORIGINAL_PHASE_MIX_MAX, 0.01, Message::SetOriginalPhaseMix),
        ]
        .spacing(SLIDER_ROW_SPACING);

        let control_column = column![controls_row1, controls_row2].spacing(SLIDER_COLUMN_SPACING);

        let phase_canvas = Canvas::new(CurveCanvas {
            points: self.phase_curve.clone(),
            y_min: 0.0,
            y_max: 1.0,
            label: "phase lock function",
            on_changed: Message::PhaseCurveChanged,
        })
        .width(Length::Fill)
        .height(CANVAS_HEIGHT);

        let mix_canvas = Canvas::new(CurveCanvas {
            points: self.mix_curve.clone(),
            y_min: 0.0,
            y_max: 1.0,
            label: "original phase mix function",
            on_changed: Message::MixCurveChanged,
        })
        .width(Length::Fill)
        .height(CANVAS_HEIGHT);

        let description = column(
            USAGE_TEXT.iter().map(|line| {
                text(*line)
                    .size(DESCRIPTION_SIZE)
                    .color(DESCRIPTION_TEXT_CLR)
                    .into()
            }).collect::<Vec<_>>()
        ).spacing(DESCRIPTION_SPACING);

        container(
            column![title, control_column, phase_canvas, mix_canvas, description]
                .spacing(CONTENT_SPACING)
                .padding([CONTENT_PADDING_V, CONTENT_PADDING_H])
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| {
            container::Style {
                background: Some(Background::Color(GUI_BG)),
                ..Default::default()
            }
        })
        .into()
    }
}

const USAGE_TEXT: &[&str] = &[
    "spectral phase locker \u{2014} FFT-based spectral phase manipulation.",
    "phase lock function: target phase per bin (-\u{03C0} \u{2013} \u{03C0}).",
    "original phase mix function: per-bin weight of original phase (0 \u{2013} 1).",
    "phase mix / original phase mix sliders: global blend weights.",
];

pub(crate) fn param_slider<'a>(
    label: &'a str,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    on_change: fn(f32) -> Message,
) -> iced::widget::Column<'a, Message> {
    column![
        text(label).size(SLIDER_TEXT_SIZE).color(Color::WHITE),
        slider(min..=max, value, move |v| on_change(v)).step(step),
        text(format!("{:.2}", value)).size(SLIDER_TEXT_SIZE).color(Color::WHITE),
    ]
    .spacing(4)
    .width(Length::Fill)
}
