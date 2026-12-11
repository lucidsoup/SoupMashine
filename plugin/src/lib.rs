//! SoupMashine's 16-pad drum engine as a VST3 / CLAP instrument.
//!
//! MIDI notes 36..=51 (C1..D#2, the usual drum-pad range) trigger pads 1..=16
//! of the built-in synthesized kit, in the same order as the MK2's pads. The
//! host's own sequencer drives it, so the engine's step sequencer is unused.

// `nih_export_vst3!` expands to `vst3_com::vtable!`, which leaves a trailing
// semicolon that rustc now flags as future-incompatible. It's upstream code; drop
// this once nih-plug's VST3 bindings are fixed.
#![allow(semicolon_in_expressions_from_non_local_macros)]

use nih_plug::prelude::*;
use soupmashine::engine::Engine;
use std::sync::Arc;

/// MIDI note that triggers pad 1 (bottom-left). Pad N plays on `FIRST_NOTE + N - 1`.
pub const FIRST_NOTE: u8 = 36;
pub const NUM_PADS: u8 = 16;

/// The pad (0-based) a MIDI note triggers, if any.
pub fn pad_for_note(note: u8) -> Option<usize> {
    note.checked_sub(FIRST_NOTE)
        .filter(|&pad| pad < NUM_PADS)
        .map(usize::from)
}

pub struct SoupMashineDrums {
    params: Arc<DrumParams>,
    engine: Engine,
    /// Mono render buffer, sized to the host's maximum block in `initialize`.
    mono: Vec<f32>,
}

#[derive(Params)]
struct DrumParams {
    #[id = "gain"]
    gain: FloatParam,
}

impl Default for DrumParams {
    fn default() -> Self {
        Self {
            gain: FloatParam::new(
                "Gain",
                util::db_to_gain(-2.0),
                FloatRange::Skewed {
                    min: util::db_to_gain(-30.0),
                    max: util::db_to_gain(6.0),
                    factor: FloatRange::gain_skew_factor(-30.0, 6.0),
                },
            )
            .with_smoother(SmoothingStyle::Logarithmic(50.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_gain_to_db(2))
            .with_string_to_value(formatters::s2v_f32_gain_to_db()),
        }
    }
}

impl Default for SoupMashineDrums {
    fn default() -> Self {
        Self {
            params: Arc::new(DrumParams::default()),
            engine: Engine::new(44_100),
            mono: Vec::new(),
        }
    }
}

impl Plugin for SoupMashineDrums {
    const NAME: &'static str = "SoupMashine Drums";
    const VENDOR: &'static str = "SoupMashine";
    const URL: &'static str = "https://github.com/lucidsoup/SoupMashine";
    const EMAIL: &'static str = "noreply@soupmashine.invalid";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        // Building the kit and sizing buffers allocates, so it happens here,
        // never on the audio thread.
        self.engine = Engine::new(buffer_config.sample_rate as u32);
        self.engine.master_gain = 1.0;
        self.engine.load_default_kit();

        let max_block = buffer_config.max_buffer_size as usize;
        self.mono = vec![0.0; max_block];
        // The engine grows an internal scratch buffer on first use; render one
        // full-size silent block now so `process` never has to.
        self.engine.render(&mut self.mono, 1);
        true
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let num_samples = buffer.samples();
        let outputs = buffer.as_slice();
        let mut next_event = context.next_event();
        let mut start = 0;

        // Render in sub-blocks split at each note so hits are sample-accurate.
        while start < num_samples {
            while let Some(event) = next_event {
                if event.timing() as usize > start {
                    break;
                }
                if let NoteEvent::NoteOn { note, velocity, .. } = event {
                    if let Some(pad) = pad_for_note(note) {
                        self.engine.trigger_pad(pad, velocity);
                    }
                }
                next_event = context.next_event();
            }

            let end = next_event
                .map(|event| (event.timing() as usize).min(num_samples))
                .unwrap_or(num_samples);
            let block = &mut self.mono[..end - start];
            self.engine.render(block, 1);

            for (offset, &sample) in block.iter().enumerate() {
                let gain = self.params.gain.smoothed.next();
                for channel in outputs.iter_mut() {
                    channel[start + offset] = sample * gain;
                }
            }
            start = end;
        }

        ProcessStatus::Normal
    }
}

impl ClapPlugin for SoupMashineDrums {
    const CLAP_ID: &'static str = "com.github.lucidsoup.soupmashine-drums";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("SoupMashine's 16-pad synthesized drum kit, played on MIDI notes 36-51");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::DrumMachine,
        ClapFeature::Sampler,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for SoupMashineDrums {
    const VST3_CLASS_ID: [u8; 16] = *b"SoupMashineDrum1";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Drum,
        Vst3SubCategory::Sampler,
    ];
}

nih_export_clap!(SoupMashineDrums);
nih_export_vst3!(SoupMashineDrums);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drum_notes_map_to_pads_in_mk2_order() {
        assert_eq!(pad_for_note(35), None);
        assert_eq!(pad_for_note(36), Some(0)); // C1: pad 1, kick
        assert_eq!(pad_for_note(51), Some(15)); // D#2: pad 16
        assert_eq!(pad_for_note(52), None);
        assert_eq!(pad_for_note(0), None);
    }
}
