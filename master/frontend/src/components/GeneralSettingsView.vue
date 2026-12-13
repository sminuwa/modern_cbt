<script setup>
import { onMounted, ref } from 'vue'
import { Settings } from 'lucide-vue-next'
import { api } from '../api'
import PageHeader from './PageHeader.vue'
import PanelCard from './PanelCard.vue'

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const saving = ref(false)
const error = ref('')
const notice = ref('')
const workflowMode = ref('approval')

const modes = [
  {
    id: 'direct',
    label: 'Direct publish',
    hint: 'Authors can publish without an approval queue.',
  },
  {
    id: 'approval',
    label: 'Approval required',
    hint: 'Submitted exams must be reviewed and approved before publish.',
  },
  {
    id: 'departmental',
    label: 'Departmental then officer',
    hint: 'Start review first, then approve, then publish.',
  },
]

async function load() {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  notice.value = ''
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    loading.value = false
    return
  }
  try {
    const settings = await api.examinationWorkflow(collegeId.value)
    workflowMode.value = settings.data?.mode || 'approval'
  } catch (e) {
    error.value = e.message
  } finally {
    loading.value = false
  }
}

async function setMode(mode) {
  if (!collegeId.value || saving.value || mode === workflowMode.value) return
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    const payload = await api.updateExaminationWorkflow(collegeId.value, { mode })
    workflowMode.value = payload.data?.mode || mode
    notice.value = 'Examination workflow updated.'
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

onMounted(load)
</script>

<template>
  <div>
    <PageHeader
      title="General Settings"
      description="College policies for examinations and publishing."
      :icon="Settings"
    />

    <p v-if="error" class="module-error">{{ error }}</p>
    <p v-else-if="notice" class="module-notice mb-4">{{ notice }}</p>

    <PanelCard title="Examination workflow" class="mb-4" body-class="p-4">
      <p class="mb-3 text-[12.5px] text-muted">
        Controls whether exams need review before a signed package can be published.
        Change this here — not on the Approval Queue.
      </p>
      <div v-if="loading" class="text-[13px] text-muted">Loading…</div>
      <div v-else class="space-y-3">
        <div class="flex flex-wrap gap-2">
          <button
            v-for="mode in modes"
            :key="mode.id"
            type="button"
            class="btn btn-sm"
            :class="workflowMode === mode.id ? 'btn-primary' : 'btn-secondary'"
            :disabled="saving"
            @click="setMode(mode.id)"
          >
            {{ mode.label }}
          </button>
        </div>
        <p class="text-[12.5px] text-muted">
          {{ modes.find((m) => m.id === workflowMode)?.hint }}
        </p>
      </div>
    </PanelCard>
  </div>
</template>
