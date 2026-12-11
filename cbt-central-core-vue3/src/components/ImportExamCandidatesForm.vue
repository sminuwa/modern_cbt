<script setup>
import { computed, ref } from 'vue'
import { Upload } from 'lucide-vue-next'

const props = defineProps({
  form: { type: Object, required: true },
  examinationTitle: { type: String, default: '' },
  formId: { type: String, default: 'import-exam-candidates-form' },
})

const emit = defineEmits(['submit'])

const fileInput = ref(null)
const fileHint = ref('')

const parsedNumbers = computed(() => parseRegistrationNumbers(props.form.numbers_text || ''))

function parseRegistrationNumbers(text) {
  const seen = new Set()
  const out = []
  for (const part of String(text).split(/[\n,;\t]+/)) {
    const n = part.trim()
    if (!n) continue
    const key = n.toLowerCase()
    if (seen.has(key)) continue
    seen.add(key)
    out.push(n)
  }
  return out
}

function onFileChange(event) {
  const file = event.target.files?.[0]
  fileHint.value = ''
  if (!file) return
  const reader = new FileReader()
  reader.onload = () => {
    const raw = String(reader.result || '')
    // Prefer first column if CSV-like; otherwise keep whole text for line splits.
    const lines = raw.split(/\r?\n/)
    const numbers = lines
      .map((line) => {
        const cell = line.split(/[,;\t]/)[0]?.trim() || ''
        // Skip header-ish first cell
        if (/^(candidate_number|matric_number|reg_number|registration_number|matric)$/i.test(cell)) {
          return ''
        }
        return cell
      })
      .filter(Boolean)
      .join('\n')
    const existing = String(props.form.numbers_text || '').trim()
    props.form.numbers_text = existing ? `${existing}\n${numbers}` : numbers
    fileHint.value = `Loaded ${file.name}`
  }
  reader.onerror = () => {
    fileHint.value = 'Could not read that file.'
  }
  reader.readAsText(file)
  event.target.value = ''
}

function pickFile() {
  fileInput.value?.click()
}
</script>

<template>
  <form :id="formId" class="stack-form import-exam" @submit.prevent="emit('submit')">
    <p v-if="examinationTitle" class="import-exam__exam">
      Registering against <strong>{{ examinationTitle }}</strong>
    </p>
    <p class="text-[12px] text-muted">
      Paste registration numbers for people already in Candidates. Matching numbers are mapped to this exam.
    </p>

    <label>
      Registration numbers
      <textarea
        v-model="form.numbers_text"
        class="control import-exam__textarea"
        rows="10"
        required
        placeholder="One per line, or comma-separated&#10;FCT/CSC/25/0001&#10;FCT/CSC/25/0002"
      />
    </label>

    <div class="import-exam__meta">
      <span class="import-exam__count">
        {{ parsedNumbers.length }} unique number{{ parsedNumbers.length === 1 ? '' : 's' }}
      </span>
      <div class="import-exam__file">
        <input
          ref="fileInput"
          type="file"
          class="sr-only"
          accept=".csv,.txt,.tsv,text/csv,text/plain"
          @change="onFileChange"
        />
        <button type="button" class="btn btn-sm btn-secondary" @click="pickFile">
          <Upload :size="14" /> Load from file
        </button>
        <span v-if="fileHint" class="text-[12px] text-muted">{{ fileHint }}</span>
      </div>
    </div>
  </form>
</template>

<style scoped>
.import-exam__exam {
  margin: 0;
  font-size: 13px;
  color: var(--muted);
}
.import-exam__exam strong {
  color: var(--ink);
  font-weight: 700;
}
.import-exam__textarea {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12.5px;
  line-height: 1.45;
  min-height: 12rem;
  resize: vertical;
}
.import-exam__meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.65rem 1rem;
  margin-top: -0.25rem;
}
.import-exam__count {
  font-size: 12.5px;
  font-weight: 600;
  color: var(--ink);
}
.import-exam__file {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}
.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}
</style>
