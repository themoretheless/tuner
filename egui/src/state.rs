use crate::diagnostics::signal_health_codes;
use pitch_core::DetectionFrame;
use std::sync::{Arc, Mutex};

pub(crate) type SharedTunerState = Arc<Mutex<TunerViewState>>;

#[derive(Clone, Default)]
pub(crate) struct TunerViewState {
    pub(crate) cents: f32,
    pub(crate) confidence: f32,
    /// Stable signal-quality diagnostic codes owned by the native client.
    pub(crate) diagnostics: Vec<&'static str>,
    /// Stream-loss recovery telemetry codes from the native backend
    /// (backend-stream-lost / backend-recovery-*).
    pub(crate) backend_diagnostics: Vec<&'static str>,
    pub(crate) error: Option<String>,
    pub(crate) frame_id: u64,
    pub(crate) frequency: Option<f32>,
    pub(crate) is_power: bool,
    pub(crate) level: f32,
    pub(crate) note: Option<String>,
    pub(crate) sample_rate: f32,
    pub(crate) spectrum: Arc<[f32]>,
    pub(crate) source_bins: usize,
    pub(crate) waveform: Arc<[f32]>,
}

impl TunerViewState {
    pub(crate) fn prepare(frame: DetectionFrame, waveform: &[f32], sample_rate: f32) -> Self {
        // One sample per horizontal pixel at the plot's maximum width.
        let points = waveform.len().min(520);
        let preview = if points == waveform.len() {
            Arc::from(waveform)
        } else {
            (0..points)
                .map(|i| waveform[i * (waveform.len() - 1) / (points - 1)])
                .collect()
        };
        Self {
            cents: frame.cents,
            confidence: normalized_ratio(frame.confidence),
            diagnostics: signal_health_codes(waveform, sample_rate),
            frequency: frame.freq,
            is_power: frame.is_power,
            level: normalized_ratio(frame.level),
            note: Some(frame.note),
            sample_rate,
            source_bins: frame.spectrum.len(),
            spectrum: Arc::from(&frame.spectrum[..frame.spectrum.len().min(200)]),
            waveform: preview,
            ..Self::default()
        }
    }

    pub(crate) fn publish(&mut self, mut next: Self) -> Self {
        next.frame_id = self.frame_id.wrapping_add(1);
        next.backend_diagnostics = std::mem::take(&mut self.backend_diagnostics);
        std::mem::replace(self, next)
    }

    #[cfg(test)]
    fn apply(&mut self, frame: DetectionFrame, waveform: &[f32], sample_rate: f32) {
        self.publish(Self::prepare(frame, waveform, sample_rate));
    }

    pub(crate) fn clear_detection(&mut self) {
        self.cents = 0.0;
        self.confidence = 0.0;
        self.diagnostics.clear();
        self.backend_diagnostics.clear();
        self.frequency = None;
        self.is_power = false;
        self.level = 0.0;
        self.note = None;
        self.source_bins = 0;
        self.spectrum = Arc::default();
        self.waveform = Arc::default();
    }
}

fn normalized_ratio(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Reduce a stream-recovery event code into the visible backend diagnostics.
/// A fatal recovery failure also surfaces as the session error.
pub(crate) fn apply_recovery_code(state: &mut TunerViewState, code: &'static str) {
    use crate::diagnostics::{
        diagnostic_hint, BACKEND_RECOVERY_ATTEMPTED, BACKEND_RECOVERY_FAILED,
        BACKEND_RECOVERY_SUCCEEDED, BACKEND_STREAM_LOST,
    };
    state.backend_diagnostics = match code {
        BACKEND_STREAM_LOST => vec![BACKEND_STREAM_LOST],
        BACKEND_RECOVERY_ATTEMPTED => vec![BACKEND_STREAM_LOST, BACKEND_RECOVERY_ATTEMPTED],
        BACKEND_RECOVERY_SUCCEEDED => vec![BACKEND_RECOVERY_SUCCEEDED],
        BACKEND_RECOVERY_FAILED => vec![BACKEND_RECOVERY_FAILED],
        _ => return,
    };
    if code == BACKEND_RECOVERY_FAILED {
        state.error = Some(diagnostic_hint(code).to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::TunerViewState;
    use pitch_core::{
        canonical_note_name, DetectionFrame, DetectorConfig, EngineConfig, FrameContext, Note,
        TunerEngine,
    };
    use tuner_test_support::{cents_error, load_session_replay_contract, read_fixture_capture};

    #[test]
    fn clamps_detector_ratios_at_the_ui_boundary() {
        let mut state = TunerViewState::default();
        state.apply(
            DetectionFrame {
                confidence: f32::NAN,
                level: 1.5,
                ..DetectionFrame::default()
            },
            &[],
            48_000.0,
        );

        assert_eq!(state.confidence, 0.0);
        assert_eq!(state.level, 1.0);
    }

    #[test]
    fn preview_preserves_fft_scale_and_checks_full_signal() {
        let mut samples = vec![0.0; 8192];
        samples[1] = 1.0;
        let state = TunerViewState::prepare(
            DetectionFrame {
                spectrum: vec![0.5; 512],
                ..Default::default()
            },
            &samples,
            48000.0,
        );
        assert_eq!(state.waveform.len(), 520);
        assert_eq!(state.source_bins, 512);
        assert_eq!(state.spectrum.len(), 200);
        assert!(state
            .diagnostics
            .contains(&crate::diagnostics::SIGNAL_CLIPPING));
    }

    #[test]
    fn cloned_view_state_shares_signal_snapshots() {
        let mut state = TunerViewState::default();
        state.apply(
            DetectionFrame {
                spectrum: vec![0.2, 0.4, 0.8],
                ..DetectionFrame::default()
            },
            &[0.1, -0.1, 0.2],
            48_000.0,
        );
        let cloned = state.clone();

        assert!(std::sync::Arc::ptr_eq(&state.waveform, &cloned.waveform));
        assert!(std::sync::Arc::ptr_eq(&state.spectrum, &cloned.spectrum));
    }

    #[test]
    fn licensed_session_replay_reaches_egui_view_state() {
        let contract = load_session_replay_contract();
        assert_eq!(contract.schema_version, 1);

        for replay_case in contract.cases {
            let capture = read_fixture_capture(&replay_case.capture);
            let sample_rate = capture.sample_rate;
            let samples = capture.samples;
            let target = Note {
                frequency: replay_case.target.frequency,
                name: canonical_note_name(&replay_case.target.name).expect("canonical target"),
                octave: replay_case.target.octave,
            };
            let mut engine = TunerEngine::with_config(EngineConfig {
                detector: DetectorConfig::default().with_frequency_range(
                    contract.range.min_frequency,
                    contract.range.max_frequency,
                ),
                frame_context: Some(FrameContext {
                    display_targets: vec![target.clone()],
                    idle_target: Some(target.clone()),
                    selected_target: Some(target.clone()),
                    tuning_targets: vec![target.clone()],
                    ..FrameContext::default()
                }),
                spectrum_bins: 0,
                ..EngineConfig::default()
            });
            let hop_samples = (sample_rate * contract.hop_seconds).round() as usize;
            let expected_note = format!("{}{}", replay_case.target.name, replay_case.target.octave);
            let mut state = TunerViewState::default();
            let mut published_frames = 0usize;
            let mut processed_frames = 0usize;

            for frame_index in 0..contract.maximum_frames {
                let start = frame_index * hop_samples;
                let end = start + contract.window_samples;
                if end > samples.len() {
                    break;
                }
                let waveform = &samples[start..end];
                let frame = engine.process(waveform, sample_rate);
                let frequency = frame.freq;
                state.apply(frame, waveform, sample_rate);
                processed_frames += 1;
                if let Some(frequency) = frequency {
                    published_frames += 1;
                    assert_eq!(
                        state.note.as_deref(),
                        Some(expected_note.as_str()),
                        "{} note",
                        replay_case.id
                    );
                    assert!(
                        cents_error(frequency, target.frequency) < 35.0,
                        "{} published {frequency:.3} Hz for {:.3} Hz target",
                        replay_case.id,
                        target.frequency
                    );
                }
            }

            assert_eq!(state.frame_id, processed_frames as u64);
            assert_eq!(state.sample_rate, sample_rate);
            assert_eq!(state.waveform.len(), contract.window_samples.min(520));
            let start = (processed_frames - 1) * hop_samples;
            for (index, sample) in state.waveform.iter().enumerate() {
                assert_eq!(
                    *sample,
                    samples[start
                        + index * (contract.window_samples - 1) / (state.waveform.len() - 1)]
                );
            }
            assert!(published_frames > 0, "{} never acquired", replay_case.id);
        }
    }
}
