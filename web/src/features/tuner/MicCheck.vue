<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue';
import { useLiveTunerPort } from '../../app/featurePorts';
import { useL10n } from '../../stores/l10n';

const tuner = useLiveTunerPort();
const { t } = useL10n();
const result = ref('');
let timer: ReturnType<typeof setTimeout> | undefined;
let peak = 0;
let disposed = false;

function cancel() {
  clearTimeout(timer);
  result.value = '';
}
watch(() => tuner.volume, level => {
  if (result.value === 'mic.try') peak = Math.max(peak, level);
});
watch([() => tuner.isListening, () => tuner.selectedInputDeviceId], cancel, { flush: 'sync' });
onBeforeUnmount(() => { disposed = true; cancel(); });

async function check() {
  cancel();
  if (!tuner.isListening) await tuner.start();
  if (disposed || !tuner.isListening) return;
  peak = tuner.volume;
  result.value = 'mic.try';
  timer = setTimeout(() => {
    result.value = peak >= 0.02 ? 'mic.pass' : 'mic.fail';
  }, 3000);
}
</script>

<template>
  <div class="control-section">
    <button type="button" class="btn btn-ghost" data-testid="check-mic" @click="check"
      :disabled="['starting', 'stopping'].includes(tuner.sessionStatus) || result === 'mic.try'">
      {{ t('mic.check') }}
    </button>
    <p role="status" data-testid="mic-result">{{ result ? t(result) : '' }}</p>
  </div>
</template>
