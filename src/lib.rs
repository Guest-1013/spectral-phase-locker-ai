mod curve;
mod dsp;
mod messages;
mod params;
mod plugin;
mod canvas;
mod gui;
pub(crate) mod consts;

use nice_plug::prelude::*;
use plugin::SpectralPhaseLocker;

// ---------------------------------------------------------------------------
// Export macros
// ---------------------------------------------------------------------------

impl ClapPlugin for SpectralPhaseLocker {
    const CLAP_ID: &'static str = "com.oh-my-pi.spectral-phase-locker";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("FFT-based spectral phase locker");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] =
        &[ClapFeature::AudioEffect, ClapFeature::Stereo];
}

impl Vst3Plugin for SpectralPhaseLocker {
    const VST3_CLASS_ID: [u8; 16] = [
        0x53, 0x50, 0x4C, 0x4F, 0x43, 0x4B, 0x45, 0x52, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x01,
    ];
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Fx,
        Vst3SubCategory::Tools,
        Vst3SubCategory::Stereo,
    ];
}

nice_export_clap!(SpectralPhaseLocker);
nice_export_vst3!(SpectralPhaseLocker);
