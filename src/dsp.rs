use realfft::num_complex::Complex;
use crate::consts::{AMPLITUDE_FLOOR, SAMPLING_BASE};

use crate::curve::{CurvePoint, lookup_curve};

/// Process every frequency bin of a real-FFT spectrum, applying the PD-style
/// additive phase mixing formula from the Pure Data `spectral-phase-locker` patch.
///
/// `spectrum` is modified in-place. The caller must ensure bin count = fft_size / 2 + 1,
/// i.e. `nyquist_bin = spectrum.len() - 1`.
pub(crate) fn process_spectrum(
    spectrum: &mut [Complex<f32>],
    phase_curve: &[CurvePoint],
    mix_curve: &[CurvePoint],
    phase_mix: f32,
    original_phase_mix: f32,
    sampling_factor_log2: i32,
) {
    let nyquist_bin = spectrum.len() - 1;
    let nyquist_f = nyquist_bin as f32;

    for k in 0..=nyquist_bin {
        let c = spectrum[k];
        let amplitude = (c.re * c.re + c.im * c.im).sqrt();

        if amplitude < AMPLITUDE_FLOOR {
            continue;
        }

        let phase = c.im.atan2(c.re);

        // Normalized frequency [0, 1]
        let freq_norm = (k as f32) / nyquist_f;

        // Sampling factor scaling with euclidean wrap
        let freq_scaled = freq_norm * SAMPLING_BASE.powi(sampling_factor_log2);
        let freq_scaled = freq_scaled.rem_euclid(1.0);

        // Look up curves
        let target_phase_norm = lookup_curve(phase_curve, freq_scaled);
        let og_mix_per_bin = lookup_curve(mix_curve, freq_scaled);

        let target_phase =
            (target_phase_norm - 0.5) * 2.0 * std::f32::consts::PI;
        let modified_phase =
            phase * og_mix_per_bin * original_phase_mix + target_phase * phase_mix;

        spectrum[k] = Complex {
            re: amplitude * modified_phase.cos(),
            im: amplitude * modified_phase.sin(),
        };
    }

    // Force DC and Nyquist bin imaginary parts to zero (required by real inverse FFT)
    spectrum[0].im = 0.0;
    spectrum[nyquist_bin].im = 0.0;
}
