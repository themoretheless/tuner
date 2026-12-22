import { BASS_WINDOW } from '../../domain/analysisWindows';
import type { Ref } from 'vue';
import { useAudioInput } from '../../composables/useAudioInput';
import { useFileAudioInput } from '../../composables/useFileAudioInput';
import { useSyntheticAudioInput } from '../../composables/useSyntheticAudioInput';
import type { TunerInputSet } from '../../ports/tunerInputSet';
import type { SyntheticAudioFixture } from '../../utils/syntheticAudio';

interface TunerInputSetOptions {
  selectedInputDeviceId: Ref<string>;
  syntheticFixture: SyntheticAudioFixture | null;
}

export function useTunerInputSet(options: TunerInputSetOptions) {
  const size = typeof location !== 'undefined' && new URLSearchParams(location.search).get('bass') === '1'
    ? BASS_WINDOW : undefined;
  return {
    file: useFileAudioInput(size),
    synthetic: useSyntheticAudioInput(options.syntheticFixture, size),
    web: useAudioInput(options.selectedInputDeviceId, size),
  } satisfies TunerInputSet;
}
