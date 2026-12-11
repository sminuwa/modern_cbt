<script setup>
import { computed, onMounted, ref } from 'vue'
import {
  CheckCircle2, ClipboardCheck, Eye, RefreshCw, RotateCcw, ShieldCheck,
} from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import RowActions from './RowActions.vue'

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const error = ref('')
const saving = ref(false)
const rows = ref([])
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null, requires_departmental_review: false })
const page = ref(1)
const perPage = ref(15)
const workflowMode = ref('approval')
const filters = ref({ q: '', status: '' })
const modal = ref(null)
const selected = ref(null)
const detail = ref(null)
const preview = ref(null)
const returnReason = ref('')
const approveNotes = ref('')
const events = ref([])

const filterSelects = computed(() => [
  {
    key: 'status',
    label: 'Status',
    options: [
      { value: 'submitted', label: 'Submitted' },
      { value: 'in_review', label: 'In review' },
      { value: 'returned', label: 'Returned' },
      { value: 'approved', label: 'Approved' },
    ],
  },
])

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return '0'
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

function actions(row) {
  return [
    { key: 'open', label: 'Review', icon: ClipboardCheck, onSelect: () => openReview(row) },
    { key: 'preview', label: 'Preview', icon: Eye, onSelect: () => openPreview(row) },
  ]
}

async function load(options = { resetPage: false }) {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    rows.value = []
    loading.value = false
    return
  }
  if (options.resetPage) page.value = 1
  try {
    const queue = await api.examinationQueue(collegeId.value, {
      q: filters.value.q || undefined,
      status: filters.value.status || undefined,
      page: page.value,
      per_page: perPage.value,
    })
    rows.value = queue.data || []
    meta.value = queue.meta || meta.value
    page.value = meta.value.current_page || page.value
    workflowMode.value = meta.value.workflow_mode || workflowMode.value || 'approval'
    try {
      const settings = await api.examinationWorkflow(collegeId.value)
      workflowMode.value = settings.data?.mode || workflowMode.value
    } catch {
      /* workflow settings optional; queue still usable */
    }
  } catch (e) {
    error.value = e.message
  } finally {
    loading.value = false
  }
}

onMounted(load)

function setFilter(key, value) {
  if (key === 'q') filters.value.q = value
  else filters.value[key] = value
  load({ resetPage: true })
}

function goToPage(next) {
  const target = Number(next)
  if (!Number.isFinite(target) || target < 1 || target > meta.value.last_page || target === page.value) return
  page.value = target
  load()
}

function changePerPage(size) {
  perPage.value = Number(size) || perPage.value
  page.value = 1
  load()
}

async function openReview(row) {
  error.value = ''
  try {
    const [exam, ev] = await Promise.all([
      api.examination(collegeId.value, row.id),
      api.examinationWorkflowEvents(collegeId.value, row.id),
    ])
    detail.value = exam.data
    selected.value = row
    events.value = ev.data || []
    returnReason.value = ''
    approveNotes.value = ''
    modal.value = 'review'
  } catch (e) {
    error.value = e.message
  }
}

async function openPreview(row) {
  try {
    const payload = await api.examinationPreview(collegeId.value, row.id)
    preview.value = payload.data
    modal.value = 'preview'
  } catch (e) {
    error.value = e.message
  }
}

async function startReview() {
  if (!detail.value) return
  saving.value = true
  error.value = ''
  try {
    const payload = await api.startExaminationReview(collegeId.value, detail.value.id)
    detail.value = payload.data
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function returnExam() {
  if (!detail.value || !returnReason.value.trim()) {
    error.value = 'Provide a return reason.'
    return
  }
  saving.value = true
  error.value = ''
  try {
    const payload = await api.returnExamination(collegeId.value, detail.value.id, {
      reason: returnReason.value.trim(),
    })
    detail.value = payload.data
    modal.value = null
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function approve() {
  if (!detail.value) return
  saving.value = true
  error.value = ''
  try {
    const payload = await api.approveExamination(collegeId.value, detail.value.id, {
      notes: approveNotes.value.trim() || undefined,
    })
    detail.value = payload.data
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function publish() {
  if (!detail.value) return
  saving.value = true
  error.value = ''
  try {
    const payload = await api.publishExamination(collegeId.value, detail.value.id, {
      direct: workflowMode.value === 'direct',
    })
    detail.value = payload.data.examination
    modal.value = null
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

const workflowLabel = computed(() => {
  if (workflowMode.value === 'direct') return 'direct publish'
  if (workflowMode.value === 'departmental') return 'departmental then officer'
  return 'approval required'
})

function statusTone(status) {
  if (status === 'approved' || status === 'published') return 'pill-ok'
  if (status === 'in_review' || status === 'submitted') return 'pill-azure'
  if (status === 'returned') return 'pill-warn'
  return 'pill-slate'
}

const columns = [
  {
    key: 'examination',
    label: 'Examination',
    exportValue: (row) => row.title,
    class: 'row-pin',
    headerClass: 'row-pin',
  },
  {
    key: 'course',
    label: 'Course',
    value: (row) => row.course?.code || '—',
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12px] text-muted',
  },
  { key: 'total_marks', label: 'Marks', class: 'text-[12px] text-muted' },
  { key: 'status', label: 'Status', value: (row) => row.status },
]
</script>

<template>
  <div>
    <PageHeader
      title="Approval Queue"
      description="Review submitted examinations, return for correction, approve, and publish."
      :icon="ClipboardCheck"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load">
          <RefreshCw :size="14" /> Refresh
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <p v-if="workflowMode === 'direct'" class="module-notice mb-4">
      College policy is <b>direct publish</b>. Authors publish from Exams — this queue is not used.
      Change this under System Settings → General Settings.
    </p>
    <p v-else class="module-notice mb-4">
      College policy is <b>{{ workflowLabel }}</b>.
      <template v-if="workflowMode === 'departmental'"> Start review before approve.</template>
      Change this under System Settings → General Settings.
    </p>

    <DataTable
      title="Pending examinations"
      :hint="pageHint"
      filename="approval-queue"
      :columns="columns"
      :rows="workflowMode === 'direct' ? [] : rows"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      :selects="filterSelects"
      search-placeholder="Search title"
      :empty-title="workflowMode === 'direct' ? 'Queue not used' : 'Queue is empty'"
      :empty-description="workflowMode === 'direct'
        ? 'Under Direct publish, finish an exam with Publish on the Exams wizard.'
        : 'Submitted examinations will appear here.'"
      :server-meta="workflowMode === 'direct' ? { ...meta, total: 0, from: null, to: null } : meta"
      @search="setFilter('q', $event)"
      @filter="setFilter"
      @page-change="goToPage"
      @per-page-change="changePerPage"
      @row-click="openReview"
    >
      <template #cell-examination="{ row }">
        <div class="flex items-center gap-2.5">
          <RowActions :menu-id="row.id" :label="row.title" :items="actions(row)" />
          <span class="min-w-0 text-[12.5px] font-semibold text-ink">{{ row.title }}</span>
        </div>
      </template>
      <template #cell-status="{ row }">
        <span class="status-pill" :class="statusTone(row.status)">{{ row.status }}</span>
      </template>
    </DataTable>

    <AppModal :open="modal === 'review'" :title="detail ? `Review · ${detail.title}` : 'Review'" size="lg" @close="modal = null">
      <div v-if="detail" class="space-y-4">
        <div class="flex flex-wrap gap-2">
          <span class="status-pill" :class="statusTone(detail.status)">{{ detail.status }}</span>
          <span class="text-[12px] text-muted">{{ detail.duration_minutes }} min · {{ detail.total_marks }} marks</span>
        </div>
        <p v-if="detail.return_reason" class="rounded-panel border border-line bg-canvas/60 px-3 py-2 text-[12px] text-muted">
          Last return: {{ detail.return_reason }}
        </p>
        <div class="text-[13px] text-ink" v-html="detail.instructions || '<p>No instructions.</p>'" />

        <div v-if="['submitted', 'in_review'].includes(detail.status)" class="space-y-2">
          <label>
            Approval notes
            <textarea v-model="approveNotes" class="control" rows="2" placeholder="Optional notes recorded with approval" />
          </label>
        </div>

        <div class="flex flex-wrap gap-2">
          <button
            v-if="detail.status === 'submitted'"
            type="button"
            class="btn btn-secondary"
            :disabled="saving"
            @click="startReview"
          >
            <ClipboardCheck :size="14" /> Start review
          </button>
          <button
            v-if="['submitted', 'in_review'].includes(detail.status)"
            type="button"
            class="btn btn-primary"
            :disabled="saving || (meta.requires_departmental_review && detail.status === 'submitted')"
            :title="meta.requires_departmental_review && detail.status === 'submitted' ? 'Start review first' : undefined"
            @click="approve"
          >
            <CheckCircle2 :size="14" /> Approve
          </button>
          <button
            v-if="detail.status === 'approved' || workflowMode === 'direct'"
            type="button"
            class="btn btn-primary"
            :disabled="saving"
            @click="publish"
          >
            <ShieldCheck :size="14" /> Publish
          </button>
        </div>

        <div v-if="['submitted', 'in_review', 'approved'].includes(detail.status)" class="space-y-2">
          <label>
            Return reason
            <textarea v-model="returnReason" class="control" rows="3" placeholder="Explain what must be corrected" />
          </label>
          <button type="button" class="btn btn-secondary" :disabled="saving" @click="returnExam">
            <RotateCcw :size="14" /> Return for correction
          </button>
        </div>

        <div>
          <p class="mb-2 text-[12px] font-semibold text-ink">Workflow audit</p>
          <ul class="space-y-1">
            <li v-for="ev in events" :key="ev.id" class="rounded-panel border border-line px-3 py-2 text-[12px]">
              <b class="text-ink">{{ ev.action }}</b>
              <span class="text-muted"> · {{ ev.from_status || '—' }} → {{ ev.to_status }}</span>
              <span v-if="ev.notes" class="mt-0.5 block text-muted">{{ ev.notes }}</span>
            </li>
          </ul>
        </div>
      </div>
      <template #footer>
        <button type="button" class="btn btn-secondary" @click="modal = null">Close</button>
        <button v-if="detail" type="button" class="btn btn-secondary" @click="openPreview(detail)">
          <Eye :size="14" /> Preview
        </button>
      </template>
    </AppModal>

    <AppModal :open="modal === 'preview'" title="Candidate-safe preview" size="lg" @close="modal = 'review'">
      <div v-if="preview" class="space-y-3">
        <p class="modal-copy">{{ preview.preview_note }}</p>
        <article
          v-for="(item, index) in (preview.sections?.[0]?.items || [])"
          :key="item.id"
          class="rounded-panel border border-line p-3"
        >
          <p class="text-[11px] font-semibold uppercase text-faint">Q{{ index + 1 }}</p>
          <div class="mt-1 text-[13px] text-ink" v-html="item.question?.stem" />
        </article>
      </div>
      <template #footer>
        <button type="button" class="btn btn-secondary" @click="modal = 'review'">Back</button>
      </template>
    </AppModal>
  </div>
</template>
