<script setup>
import { computed, onMounted, ref } from 'vue'
import { Download, FileSpreadsheet, RefreshCw } from 'lucide-vue-next'
import { api } from '../api'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const exporting = ref(false)
const error = ref('')
const rows = ref([])
const exams = ref([])
const meta = ref({ current_page: 1, last_page: 1, per_page: 25, total: 0, from: null, to: null })
const page = ref(1)
const perPage = ref(25)
const filters = ref({ q: '', status: '', examination_id: '' })
const attendance = ref(null)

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

const columns = [
  {
    key: 'candidate',
    label: 'Candidate',
    exportValue: (row) => `${row.candidate_number} ${row.candidate_name || ''}`.trim(),
  },
  {
    key: 'examination',
    label: 'Examination',
    value: (row) => row.examination_title || '—',
  },
  {
    key: 'score',
    label: 'Score',
    value: (row) => formatScore(row),
  },
  {
    key: 'percentage',
    label: '%',
    value: (row) => (row.percentage == null || row.percentage === '' ? '—' : `${Number(row.percentage).toFixed(1)}%`),
  },
  { key: 'status', label: 'Status', value: (row) => row.status },
]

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
    attendance.value = null
    loading.value = false
    return
  }
  if (options.resetPage) page.value = 1
  try {
    await loadExams()
    const [resultsPayload, attendancePayload] = await Promise.all([
      api.results(collegeId.value, {
        q: filters.value.q || undefined,
        status: filters.value.status || undefined,
        examination_id: filters.value.examination_id || undefined,
        page: page.value,
        per_page: perPage.value,
      }),
      api
        .reportsAttendance(collegeId.value, {
          examination_id: filters.value.examination_id || undefined,
          status: filters.value.status || undefined,
        })
        .catch(() => null),
    ])
    rows.value = resultsPayload.data || []
    meta.value = resultsPayload.meta || meta.value
    page.value = meta.value.current_page || page.value
    attendance.value = attendancePayload?.data || null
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

async function exportCsv() {
  if (!collegeId.value) return
  exporting.value = true
  error.value = ''
  try {
    const { blob, filename } = await api.exportResults(collegeId.value, {
      examination_id: filters.value.examination_id || undefined,
      status: filters.value.status || undefined,
    })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = filename
    a.click()
    URL.revokeObjectURL(url)
  } catch (e) {
    error.value = e.message
  } finally {
    exporting.value = false
  }
}

function formatScore(row) {
  return `${row.raw_score ?? '—'} / ${row.total_marks ?? '—'}`
}
</script>

<template>
  <div>
    <PageHeader
      title="Reports"
      description="Exportable result sets and centre-linked attempt counts for the active college."
      :icon="FileSpreadsheet"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" :disabled="loading" @click="load">
          <RefreshCw :size="14" /> Refresh
        </button>
        <button
          type="button"
          class="btn btn-primary"
          :disabled="exporting || !collegeId"
          @click="exportCsv"
        >
          <Download :size="14" />
          {{ exporting ? 'Exporting…' : 'Export CSV' }}
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <div v-if="attendance" class="mb-4 grid gap-3 sm:grid-cols-3">
      <div class="rounded-xl border border-line bg-white px-4 py-3">
        <p class="text-[11px] uppercase tracking-wide text-muted">Scored attempts</p>
        <p class="mt-1 font-display text-[20px] font-bold">{{ attendance.scored_attempts }}</p>
      </div>
      <div class="rounded-xl border border-line bg-white px-4 py-3">
        <p class="text-[11px] uppercase tracking-wide text-muted">With centre</p>
        <p class="mt-1 font-display text-[20px] font-bold">{{ attendance.with_centre }}</p>
      </div>
      <div class="rounded-xl border border-line bg-white px-4 py-3">
        <p class="text-[11px] uppercase tracking-wide text-muted">Without centre</p>
        <p class="mt-1 font-display text-[20px] font-bold">{{ attendance.without_centre }}</p>
      </div>
    </div>

    <DataTable
      title="Result report"
      :hint="pageHint"
      filename="results-report"
      :columns="columns"
      :rows="rows"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      :selects="filterSelects"
      search-placeholder="Search candidate number or name"
      empty-title="No report rows"
      empty-description="Score centre submissions first, then export from here."
      :server-meta="meta"
      search-mode="server"
      @search="setFilter('q', $event)"
      @filter="setFilter"
      @page-change="goToPage"
      @per-page-change="changePerPage"
    >
      <template #cell-candidate="{ row }">
        <div class="min-w-0">
          <p class="text-[12.5px] font-semibold text-ink">{{ row.candidate_number }}</p>
          <p class="text-[11px] text-muted truncate">{{ row.candidate_name || '—' }}</p>
        </div>
      </template>
    </DataTable>
  </div>
</template>
