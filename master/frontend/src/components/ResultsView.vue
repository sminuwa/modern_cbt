<script setup>
import { computed, onMounted, ref } from 'vue'
import {
  CheckCircle2, Eye, FileBarChart2, RefreshCw, ShieldCheck,
} from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import RowActions from './RowActions.vue'

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const collegeLabel = ref('')
const loading = ref(true)
const saving = ref(false)
const error = ref('')
const rows = ref([])
const exams = ref([])
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })
const page = ref(1)
const perPage = ref(15)
const filters = ref({ q: '', status: '', examination_id: '' })
const modal = ref(null)
const detail = ref(null)

const pageDescription = computed(() => {
  const base =
    'Provisional scores from centre submissions. Approve and publish when ready.'
  if (!collegeLabel.value) return base
  return `${base} Active college: ${collegeLabel.value}.`
})

const emptyDescription = computed(() => {
  if (!collegeId.value) {
    return 'Open Colleges and click Use college for the institution that owns the exam (e.g. Kaduna), then refresh.'
  }
  const where = collegeLabel.value ? ` for ${collegeLabel.value}` : ' for this college'
  return `No scored results yet${where}. Confirm the active college matches the centre that pushed, then use Refresh. Scores are created when Master receives submission events (not only answer drafts).`
})

const filterSelects = computed(() => [
  {
    key: 'examination_id',
    label: 'Exam',
    options: exams.value.map((e) => ({ value: e.id, label: e.title })),
  },
  {
    key: 'status',
    label: 'Status',
    options: [
      { value: 'provisional', label: 'Provisional' },
      { value: 'approved', label: 'Approved' },
      { value: 'published', label: 'Published' },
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
    { key: 'open', label: 'View', icon: Eye, onSelect: () => openDetail(row) },
    {
      key: 'approve',
      label: 'Approve',
      icon: CheckCircle2,
      show: row.status === 'provisional',
      onSelect: () => approve(row),
    },
    {
      key: 'publish',
      label: 'Publish',
      icon: ShieldCheck,
      show: row.status === 'approved',
      onSelect: () => publish(row),
    },
  ]
}

async function loadCollegeLabel() {
  collegeLabel.value = ''
  if (!collegeId.value) return
  try {
    const payload = await api.college(collegeId.value)
    const c = payload.data || payload
    const code = String(c.code || '').trim()
    const name = String(c.name || '').trim()
    collegeLabel.value = code && name ? `${code} — ${name}` : name || code || collegeId.value
  } catch {
    collegeLabel.value = collegeId.value
  }
}

async function loadExams() {
  if (!collegeId.value) {
    exams.value = []
    return
  }
  try {
    const payload = await api.examinations(collegeId.value, { per_page: 100 })
    exams.value = payload.data || []
  } catch {
    exams.value = []
  }
}

async function load(options = { resetPage: false }) {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    rows.value = []
    collegeLabel.value = ''
    loading.value = false
    return
  }
  if (options.resetPage) page.value = 1
  try {
    await Promise.all([loadCollegeLabel(), loadExams()])
    const payload = await api.results(collegeId.value, {
      q: filters.value.q || undefined,
      status: filters.value.status || undefined,
      examination_id: filters.value.examination_id || undefined,
      page: page.value,
      per_page: perPage.value,
    })
    rows.value = payload.data || []
    meta.value = payload.meta || meta.value
    page.value = meta.value.current_page || page.value
  } catch (e) {
    error.value = e.message
    rows.value = []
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

async function openDetail(row) {
  error.value = ''
  try {
    const payload = await api.result(collegeId.value, row.id)
    detail.value = payload.data
    modal.value = 'detail'
  } catch (e) {
    error.value = e.message
  }
}

async function approve(row) {
  saving.value = true
  error.value = ''
  try {
    await api.approveResult(collegeId.value, row.id)
    if (detail.value?.id === row.id) {
      const payload = await api.result(collegeId.value, row.id)
      detail.value = payload.data
    }
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function publish(row) {
  saving.value = true
  error.value = ''
  try {
    await api.publishResult(collegeId.value, row.id)
    if (detail.value?.id === row.id) {
      const payload = await api.result(collegeId.value, row.id)
      detail.value = payload.data
    }
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function statusTone(status) {
  if (status === 'published') return 'pill-ok'
  if (status === 'approved') return 'pill-azure'
  if (status === 'provisional') return 'pill-warn'
  return 'pill-slate'
}

function formatScore(row) {
  const raw = row.raw_score ?? '—'
  const total = row.total_marks ?? '—'
  return `${raw} / ${total}`
}

function formatPct(row) {
  if (row.percentage == null || row.percentage === '') return '—'
  return `${Number(row.percentage).toFixed(1)}%`
}

const columns = [
  {
    key: 'candidate',
    label: 'Candidate',
    exportValue: (row) => `${row.candidate_number} ${row.candidate_name || ''}`.trim(),
    class: 'row-pin',
    headerClass: 'row-pin',
  },
  {
    key: 'examination',
    label: 'Examination',
    value: (row) => row.examination_title || '—',
    class: 'text-[12px] text-muted',
  },
  {
    key: 'score',
    label: 'Score',
    value: (row) => formatScore(row),
    class: 'text-[12px] text-muted',
  },
  {
    key: 'percentage',
    label: '%',
    value: (row) => formatPct(row),
    class: 'text-[12px] text-muted',
  },
  { key: 'status', label: 'Status', value: (row) => row.status },
]

const manualCount = computed(() => {
  const scores = detail.value?.question_scores
  if (!Array.isArray(scores)) return 0
  return scores.filter((s) => s.needs_manual).length
})
</script>

<template>
  <div>
    <PageHeader
      title="Results"
      :description="pageDescription"
      :icon="FileBarChart2"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load">
          <RefreshCw :size="14" /> Refresh
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <DataTable
      title="Examination results"
      :hint="pageHint"
      filename="results"
      :columns="columns"
      :rows="rows"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      :selects="filterSelects"
      search-placeholder="Search candidate number or name"
      empty-title="No results for this college"
      :empty-description="emptyDescription"
      :server-meta="meta"
      search-mode="server"
      @search="setFilter('q', $event)"
      @filter="setFilter"
      @page-change="goToPage"
      @per-page-change="changePerPage"
      @row-click="openDetail"
    >
      <template #cell-candidate="{ row }">
        <div class="flex items-center gap-2.5">
          <RowActions :menu-id="row.id" :label="row.candidate_number" :items="actions(row)" />
          <div class="min-w-0">
            <p class="text-[12.5px] font-semibold text-ink">{{ row.candidate_number }}</p>
            <p class="text-[11px] text-muted truncate">{{ row.candidate_name || '—' }}</p>
          </div>
        </div>
      </template>
      <template #cell-status="{ row }">
        <span class="status-pill" :class="statusTone(row.status)">{{ row.status }}</span>
      </template>
    </DataTable>

    <AppModal
      :open="modal === 'detail'"
      :title="detail ? `Result · ${detail.candidate_number}` : 'Result'"
      size="lg"
      @close="modal = null"
    >
      <div v-if="detail" class="space-y-4">
        <div class="flex flex-wrap gap-2 items-center">
          <span class="status-pill" :class="statusTone(detail.status)">{{ detail.status }}</span>
          <span class="text-[12px] text-muted">
            {{ detail.examination_title || 'Examination' }}
            · {{ formatScore(detail) }}
            · {{ formatPct(detail) }}
          </span>
        </div>
        <p class="text-[13px] text-ink">
          <b>{{ detail.candidate_name || detail.candidate_number }}</b>
          <span class="text-muted"> · scored {{ detail.scored_at || '—' }}</span>
        </p>
        <p v-if="manualCount" class="rounded-panel border border-line bg-canvas/60 px-3 py-2 text-[12px] text-muted">
          {{ manualCount }} question(s) need manual marking (essay / unsupported types). V1 awards 0 until moderated.
        </p>

        <div class="flex flex-wrap gap-2">
          <button
            v-if="detail.status === 'provisional'"
            type="button"
            class="btn btn-primary"
            :disabled="saving"
            @click="approve(detail)"
          >
            <CheckCircle2 :size="14" /> Approve
          </button>
          <button
            v-if="detail.status === 'approved'"
            type="button"
            class="btn btn-primary"
            :disabled="saving"
            @click="publish(detail)"
          >
            <ShieldCheck :size="14" /> Publish
          </button>
        </div>

        <div v-if="Array.isArray(detail.question_scores) && detail.question_scores.length">
          <p class="mb-2 text-[12px] font-semibold text-ink">Question breakdown</p>
          <ul class="space-y-1 max-h-72 overflow-auto">
            <li
              v-for="(qs, idx) in detail.question_scores"
              :key="qs.item_id || idx"
              class="rounded-panel border border-line px-3 py-2 text-[12px]"
            >
              <b class="text-ink">Q{{ idx + 1 }}</b>
              <span class="text-muted"> · {{ qs.type }} · {{ qs.awarded }}/{{ qs.marks }}</span>
              <span v-if="qs.needs_manual" class="text-muted"> · needs manual</span>
              <span v-else-if="qs.correct" class="text-muted"> · correct</span>
              <span v-else-if="qs.answered" class="text-muted"> · incorrect</span>
              <span v-else class="text-muted"> · blank</span>
            </li>
          </ul>
        </div>
      </div>
      <template #footer>
        <button type="button" class="btn btn-secondary" @click="modal = null">Close</button>
      </template>
    </AppModal>
  </div>
</template>
