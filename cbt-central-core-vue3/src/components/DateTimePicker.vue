<script setup>
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import flatpickr from 'flatpickr'
import 'flatpickr/dist/flatpickr.min.css'

const props = defineProps({
  modelValue: { type: String, default: '' },
  disabled: { type: Boolean, default: false },
  required: { type: Boolean, default: false },
  placeholder: { type: String, default: 'Select date and time' },
  /** Optional lower bound as `YYYY-MM-DDTHH:mm` — past dates relative to now are always allowed. */
  min: { type: String, default: '' },
  allowInput: { type: Boolean, default: true },
})

const emit = defineEmits(['update:modelValue'])

const inputEl = ref(null)
let fp = null

function toPickerDate(value) {
  const raw = String(value || '').trim()
  if (!raw) return null
  // Prefer wall-clock parse for datetime-local style values.
  const m = raw.match(/^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})(?::(\d{2}))?/)
  if (m) {
    return new Date(
      Number(m[1]),
      Number(m[2]) - 1,
      Number(m[3]),
      Number(m[4]),
      Number(m[5]),
      Number(m[6] || 0),
    )
  }
  const d = new Date(raw)
  return Number.isNaN(d.getTime()) ? null : d
}

function fromPickerDate(date) {
  if (!date) return ''
  const pad = (n) => String(n).padStart(2, '0')
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`
}

function syncFromModel() {
  if (!fp) return
  const next = toPickerDate(props.modelValue)
  const current = fp.selectedDates[0] ? fromPickerDate(fp.selectedDates[0]) : ''
  const desired = props.modelValue || ''
  if (current === desired) return
  if (next) fp.setDate(next, false)
  else fp.clear(false)
}

function applyMin() {
  if (!fp) return
  const minDate = toPickerDate(props.min)
  fp.set('minDate', minDate || undefined)
}

onMounted(() => {
  if (!inputEl.value) return
  fp = flatpickr(inputEl.value, {
    enableTime: true,
    time_24hr: true,
    allowInput: props.allowInput,
    clickOpens: true,
    disableMobile: true,
    dateFormat: 'Y-m-d H:i',
    altInput: true,
    altFormat: 'd M Y, H:i',
    altInputClass: 'control datetime-picker__alt',
    defaultDate: toPickerDate(props.modelValue) || undefined,
    minDate: toPickerDate(props.min) || undefined,
    onChange(selectedDates) {
      emit('update:modelValue', selectedDates[0] ? fromPickerDate(selectedDates[0]) : '')
    },
    onClose(selectedDates, _str, instance) {
      // Keep typed altInput values when allowInput is on.
      if (!props.allowInput) return
      const parsed = instance.parseDate(instance.altInput?.value || '', instance.config.altFormat)
      if (parsed) {
        instance.setDate(parsed, true)
      } else if (!(selectedDates && selectedDates[0]) && !(props.modelValue || '').trim()) {
        emit('update:modelValue', '')
      }
    },
  })
  if (props.disabled) fp.altInput.disabled = true
})

watch(
  () => props.modelValue,
  () => syncFromModel(),
)

watch(
  () => props.min,
  () => applyMin(),
)

watch(
  () => props.disabled,
  (disabled) => {
    if (!fp?.altInput) return
    fp.altInput.disabled = !!disabled
    if (disabled) fp.close()
  },
)

onBeforeUnmount(() => {
  if (fp) {
    fp.destroy()
    fp = null
  }
})
</script>

<template>
  <div class="datetime-picker" :class="{ 'is-disabled': disabled }">
    <input
      ref="inputEl"
      type="text"
      class="control"
      :required="required"
      :disabled="disabled"
      :placeholder="placeholder"
      autocomplete="off"
    />
  </div>
</template>
