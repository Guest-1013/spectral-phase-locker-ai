use std::num::NonZeroU32;
use std::sync::Arc;

use nice_plug::{
    prelude::*,
    util::StftHelper,
};
use nice_plug_iced::{
    create_iced_editor, application,
};
use nice_plug_iced::iced;

use realfft::{RealFftPlanner, RealToComplex, ComplexToReal};
use rustfft::num_complex::Complex;

use crate::curve::lookup_curve;
use crate::params::{SpectralPhaseLockerParams, GuiSharedState};
use crate::gui::SpectralPhaseLockerGui;

// ---------------------------------------------------------------------------
// Plugin
// ---------------------------------------------------------------------------

pub(crate) struct SpectralPhaseLocker {
    params: Arc<SpectralPhaseLockerParams>,

    // STFT
    stft: StftHelper,
    current_fft_size: usize,
    current_block_size: usize,

    // FFT
    fwd_plan: Option<Arc<dyn RealToComplex<f32>>>,
    inv_plan: Option<Arc<dyn ComplexToReal<f32>>>,
    real_input: Vec<f32>,
    spectrum: Vec<Complex<f32>>,
    real_output: Vec<f32>,
    fft_scratch: Vec<Complex<f32>>,

    // GUI notification
    notifier: iced::PollSubNotifier,
}

impl Default for SpectralPhaseLocker {
    fn default() -> Self {
        let params = Arc::new(SpectralPhaseLockerParams::default());
        let fft_size = 1 << params.block_size_log2.value() as usize;

        Self {
            params,
            stft: StftHelper::new(2, fft_size, 0),
            current_fft_size: 0,
            current_block_size: 0,
            fwd_plan: None,
            inv_plan: None,
            real_input: Vec::new(),
            spectrum: Vec::new(),
            real_output: Vec::new(),
            fft_scratch: Vec::new(),
            notifier: Default::default(),
        }
    }
}

impl SpectralPhaseLocker {
    fn reinit(&mut self, fft_size: usize, block_size: usize, num_channels: usize) {
        // Only re-init if something changed
        if fft_size == self.current_fft_size && block_size == self.current_block_size {
            return;
        }

        // Re-create STFT helper (ring buffer always = fft_size; overlap handled via overlap_times)
        self.stft = StftHelper::new(num_channels, fft_size, 0);

        // Re-plan FFT
        let mut planner = RealFftPlanner::<f32>::new();
        let fwd = planner.plan_fft_forward(fft_size);
        let inv = planner.plan_fft_inverse(fft_size);

        // Pre-allocate buffers
        self.real_input = fwd.make_input_vec();
        self.spectrum = fwd.make_output_vec();
        self.real_output = inv.make_output_vec();

        let fwd_scratch_len = fwd.get_scratch_len();
        let inv_scratch_len = inv.get_scratch_len();
        self.fft_scratch = vec![
            Complex { re: 0.0, im: 0.0 };
            fwd_scratch_len.max(inv_scratch_len)
        ];

        self.fwd_plan = Some(fwd);
        self.inv_plan = Some(inv);

        self.current_fft_size = fft_size;
        self.current_block_size = block_size;
    }

    fn get_fft_config(&self) -> (usize, usize, usize) {
        let fft_size = 1 << self.params.block_size_log2.value() as usize;
        let overlap_log2 = self.params.overlap_log2.value() as usize;
        let block_size = fft_size >> overlap_log2;
        (fft_size, block_size, 1 << overlap_log2)
    }
}

impl Plugin for SpectralPhaseLocker {
    const NAME: &'static str = "Spectral Phase Locker";
    const VENDOR: &'static str = "Oh My Pi";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];

    const SAMPLE_ACCURATE_AUTOMATION: bool = false;
    const HARD_REALTIME_ONLY: bool = false;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        audio_io_layout: &AudioIOLayout,
        _buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        let (fft_size, block_size, _) = self.get_fft_config();
        let num_channels = audio_io_layout
            .main_output_channels
            .map(|n| n.get() as usize)
            .unwrap_or(2);
        self.reinit(fft_size, block_size, num_channels);
        true
    }

    fn reset(&mut self) {
        // STFT state resets on next process cycle.
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let (fft_size, block_size, overlap_times) = self.get_fft_config();
        let num_channels = buffer.channels();

        // Re-init if config changed
        if fft_size != self.current_fft_size || block_size != self.current_block_size {
            self.reinit(fft_size, block_size, num_channels);
        }

        // Read curves for this block
        let mut phase_curve = self.params.phase_curve.read().unwrap_or_else(|e| e.into_inner()).clone();
        phase_curve
            .sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal));
        let mut mix_curve = self.params.mix_curve.read().unwrap_or_else(|e| e.into_inner()).clone();
        mix_curve.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal));

        // Read smoothed parameters
        let phase_mix = self.params.phase_mix.smoothed.next();
        let original_phase_mix = self.params.original_phase_mix.smoothed.next();
        let sampling_factor_log2 = self.params.sampling_factor_log2.value();

        // Prepare FFT references
        let fwd_plan = self
            .fwd_plan
            .as_ref()
            .expect("FFT forward plan not initialized");
        let inv_plan = self
            .inv_plan
            .as_ref()
            .expect("FFT inverse plan not initialized");

        let nyquist_bin = fft_size / 2;
        let fft_size_f = fft_size as f32;
        let nyquist_f = nyquist_bin as f32;

        self.stft.process_overlap_add(
            buffer,
            overlap_times,
            |_channel, window_buffer| {
                let buf_len = window_buffer.len().min(fft_size);

                // Copy to real input
                self.real_input[..buf_len].copy_from_slice(&window_buffer[..buf_len]);
                for v in &mut self.real_input[buf_len..fft_size] {
                    *v = 0.0;
                }

                // Forward FFT
                fwd_plan
                    .process_with_scratch(
                        &mut self.real_input,
                        &mut self.spectrum,
                        &mut self.fft_scratch,
                    )
                    .expect("forward FFT failed");

                // Process each frequency bin
                for k in 0..=nyquist_bin {
                    let c = self.spectrum[k];
                    let amplitude = (c.re * c.re + c.im * c.im).sqrt();

                    if amplitude < 1e-10 {
                        continue;
                    }

                    let phase = c.im.atan2(c.re);

                    // Normalized frequency [0, 1]
                    let freq_norm = (k as f32) / nyquist_f;

                    // Sampling factor scaling with euclidean wrap
                    let freq_scaled = freq_norm * 2.0f32.powi(sampling_factor_log2);
                    let freq_scaled = freq_scaled.rem_euclid(1.0);

                    // Look up curves
                    let target_phase_norm = lookup_curve(&phase_curve, freq_scaled);
                    let og_mix_per_bin = lookup_curve(&mix_curve, freq_scaled);

                    let target_phase =
                        (target_phase_norm - 0.5) * 2.0 * std::f32::consts::PI;
                    let eff_mix = (phase_mix * (1.0 - og_mix_per_bin * original_phase_mix))
                        .clamp(0.0, 1.0);

                    let modified_phase = phase * (1.0 - eff_mix) + target_phase * eff_mix;

                    self.spectrum[k] = Complex {
                        re: amplitude * modified_phase.cos(),
                        im: amplitude * modified_phase.sin(),
                    };
                }
                // Force DC and Nyquist bin imaginary parts to zero (required by real inverse FFT)
                self.spectrum[0].im = 0.0;
                self.spectrum[nyquist_bin].im = 0.0;


                // Inverse FFT
                inv_plan
                    .process_with_scratch(

                        &mut self.spectrum,
                        &mut self.real_output,
                        &mut self.fft_scratch,
                    )
                    .expect("inverse FFT failed");

                // Normalize and write back
                let norm = 1.0 / fft_size_f;
                for (out, &inp) in window_buffer.iter_mut().zip(self.real_output.iter()) {
                    *out = inp * norm;
                }
            },
        );

        self.notifier.notify();
        ProcessStatus::Normal
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params = self.params.clone();
        let window_state = self.params.window_state.clone();
        let notifier = self.notifier.clone();

        let editor_state = GuiSharedState;

        let editor = create_iced_editor(
            window_state,
            editor_state,
            notifier,
            nice_plug_iced::EditorSettings::default(),
            move |_editor_state, nice_ctx| {
                let params = params.clone();
                application(
                    _editor_state,
                    nice_ctx,
                    move |_es, nice_ctx| SpectralPhaseLockerGui::new(params.clone(), nice_ctx),
                    SpectralPhaseLockerGui::update,
                    SpectralPhaseLockerGui::view,
                )
                .title("Spectral Phase Locker")
                .subscription(|_state| {
                    iced::poll_events().map(|_| crate::params::Message::Poll)
                })
                .run()
            },
        );

        if let Some(editor) = &editor {
            editor.set_scale_factor(1.0);
        }

        editor
    }
}
