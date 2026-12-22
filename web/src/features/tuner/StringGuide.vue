<script setup lang="ts">
import { ref, watch } from 'vue';
import { useLiveTunerPort } from '../../app/featurePorts';
import { useL10n } from '../../stores/l10n';

const tuner = useLiveTunerPort();
const { t } = useL10n();
const running = ref(false);
const complete = ref(false);
let since = 0;
let previous = 0;
let expectedIndex = 0;

function stop() {
  since = 0;
  running.value = false;
  complete.value = false;
}
function toggle() {
  if (running.value) return stop();
  complete.value = false;
  expectedIndex = 0;
  if (tuner.selectedStringIndex !== 0) tuner.toggleString(tuner.strings[0], 0);
  running.value = true;
}

watch(() => tuner.currentTuning, stop);
watch(() => tuner.selectedStringIndex, index => {
  since = 0;
  if (index == null || index !== expectedIndex) stop();
  else complete.value = false;
});
watch(() => tuner.detectionFrame, frame => {
  if (!running.value) return;
  const index = tuner.selectedStringIndex;
  const now = performance.now();
  if (frame.pipeline.decision === 'held' || index == null || !tuner.strings[index] || !tuner.isListening || !frame.freq || !tuner.isInTune
      || Math.abs(1200 * Math.log2(frame.freq / tuner.strings[index].frequency)) > 5) {
    since = 0;
    return;
  }
  // Require fresh frames, so a suspended tab cannot finish a string.
  if (!since || now - previous > 250) since = now;
  previous = now;
  if (now - since < 600) return;
  since = 0;
  const next = tuner.strings[index + 1];
  if (next) {
    expectedIndex = index + 1;
    tuner.toggleString(next, expectedIndex);
  } else {
    stop();
    complete.value = true;
  }
});
</script>

<template>
  <button class="btn btn-ghost" type="button" data-testid="guide" :aria-pressed="running" @click="toggle">
    {{ t(running ? 'guide.stop' : 'guide.start') }}
    <span v-if="running">{{ (tuner.selectedStringIndex ?? 0) + 1 }}/{{ tuner.strings.length }}</span>
  </button>
  <p v-if="complete" role="status">{{ t('guide.done') }}</p>
</template>
