<script setup>
import { computed, onMounted, onBeforeUnmount, ref, watch } from 'vue'
import {
  ClipboardList, Plus, RefreshCw, UserMinus, UserCheck, Users,
} from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import RegisterCandidatesForm from './RegisterCandidatesForm.vue'
import RowActions from './RowActions.vue'

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const error = ref('')
const notice = ref('')
const saving = ref(false)
const rows = ref([])
const candidates = ref([])
const examinations = ref([])
const academic = ref({
  programmes: [], departments: [], levels: [], sessions: [], courses: [], semesters: [],
})
const registeredIds = ref([])
const filters = ref({
  q: '',
  mode: '',
  status: 'registered',
  course_id: '',
  session_id: '',
  semester_id: '',
  examination_id: '',
  eligible: '',
})
const page = ref(1)
const perPage = ref(15)
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })
const modal = ref(null)
const checkedCandidateIds = ref([])
const form = ref(emptyForm())
const candidateSearchTimer = ref(null)

function emptyForm() {
  return {
    mode: 'open',
    label: '',
    examination_id: '',
    course_id: '',
    session_id: '',
    semester_id: '',
    candidate_q: '',
    import_course_id: '',
    import_session_id: '',
  }
}

const focusedExam = computed(() =>
  examinations.value.find((e) => e.id === filters.value.examination_id) || null,
)

const filterSelects = computed(() => {
  const selects = [
    {
      key: 'examination_id',
      label: 'Examination',
      options: (examinations.value || []).map((e) => ({
        value: e.id,
        label: e.title,
      })),
    },
    {
      key: 'status',
      label: 'Status',
      options: [
        { value: 'registered', label: 'Registered' },
        { value: 'dropped', label: 'Dropped' },
        { value: 'blocked', label: 'Blocked' },
        { value: 'completed', label: 'Completed' },
        { value: '', label: 'Any status' },
      ],
    },
  ]
  if (!filters.value.examination_id) {
    selects.push({
      key: 'mode',
      label: 'Type',
      options: [
        { value: 'open', label: 'Examination' },
        { value: 'course', label: 'Course' },
        { value: 'event', label: 'Event' },
      ],
    })
  }
  return selects
})

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return focusedExam.value ? 'No candidates registered' : '0 registrations'
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

const tableTitle = computed(() =>
  focusedExam.value ? `Registered · ${focusedExam.value.title}` : 'Registrations',
)

const headerDescription = computed(() =>
  focusedExam.value
    ? 'Candidates registered for this examination for centre delivery. Add more, or drop a registration.'
    : 'Register candidates for an examination (or a course sitting / event). Pick an exam above to focus the list.',
)

function sittingLabel(row) {
  if (row.mode === 'open' || row.examination_id) {
    return row.examination?.title || 'Examination'
  }
  if (row.mode === 'course') {
    const bits = [row.course?.code, row.session?.code || row.session?.name, row.semester?.name]
    return bits.filter(Boolean).join(' · ') || 'Course sitting'
  }
  if (row.mode === 'event') return row.label || 'Event'
  return '—'
}

function statusLabel(status) {
  if (status === 'registered') return 'Registered'
  return status || '—'
}

function actions(row) {
  const items = []
  if (row.status === 'registered') {
    items.push({
      key: 'drop',
      label: 'Drop registration',
      icon: UserMinus,
      danger: true,
      onSelect: () => setStatus(row, 'dropped'),
    })
    items.push({
      key: 'block',
      label: 'Block',
      icon: UserMinus,
      danger: true,
      onSelect: () => setStatus(row, 'blocked'),
    })
  } else {
    items.push({
      key: 'restore',
      label: 'Mark registered',
      icon: UserCheck,
      onSelect: () => setStatus(row, 'registered'),
    })
  }
  return items
}

async function loadCatalog() {
  if (!collegeId.value) return
  const [academicPayload, examPayload] = await Promise.all([
    api.academic(collegeId.value, { options: 1 }),
    api.examinations(collegeId.value, { per_page: 100 }).catch(() => ({ data: [] })),
  ])
  academic.value = academicPayload.data || academicPayload
  examinations.value = examPayload.data || []
}

async function loadCandidates(q = '') {
  if (!collegeId.value) return
  try {
    const payload = await api.candidates(collegeId.value, {
      per_page: 100,
      status: 'active',
      q: q || undefined,
    })
    candidates.value = payload.data || []
  } catch {
    candidates.value = []
  }
}

async function loadRegisteredIds(examinationId) {
  if (!collegeId.value || !examinationId) {
    registeredIds.value = []
    return
  }
  try {
    const payload = await api.registrations(collegeId.value, {
      examination_id: examinationId,
      status: 'registered',
      per_page: 100,
      page: 1,
    })
    const ids = (payload.data || []).map((r) => r.candidate_id || r.candidate?.id).filter(Boolean)
    // If more pages, fetch remaining quickly
    const last = payload.meta?.last_page || 1
    if (last > 1) {
      const pages = await Promise.all(
        Array.from({ length: Math.min(last - 1, 4) }, (_, i) =>
          api.registrations(collegeId.value, {
            examination_id: examinationId,
            status: 'registered',
            per_page: 100,
            page: i + 2,
          }),
        ),
      )
      for (const p of pages) {
        for (const r of p.data || []) {
          const id = r.candidate_id || r.candidate?.id
          if (id) ids.push(id)
        }
      }
    }
    registeredIds.value = [...new Set(ids)]
  } catch {
    registeredIds.value = []
  }
}

async function load(options = { resetPage: false }) {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  if (options.resetPage) page.value = 1
  try {
    if (!collegeId.value) {
      rows.value = []
      meta.value = { current_page: 1, last_page: 1, per_page: perPage.value, total: 0, from: null, to: null }
      return
    }
    const payload = await api.registrations(collegeId.value, {
      q: filters.value.q || undefined,
      mode: filters.value.examination_id ? 'open' : (filters.value.mode || undefined),
      status: filters.value.status || undefined,
      course_id: filters.value.course_id || undefined,
      session_id: filters.value.session_id || undefined,
      semester_id: filters.value.semester_id || undefined,
      examination_id: filters.value.examination_id || undefined,
      eligible: filters.value.eligible || undefined,
      page: page.value,
      per_page: perPage.value,
    })
    rows.value = payload.data || []
    meta.value = payload.meta || meta.value
  } catch (e) {
    error.value = e.message
    rows.value = []
  } finally {
    loading.value = false
  }
}

function setFilter(key, value) {
  filters.value[key] = value
  if (key === 'examination_id') {
    filters.value.mode = value ? 'open' : filters.value.mode
  }
  load({ resetPage: true })
}

function goToPage(next) {
  page.value = next
  load()
}

function changePerPage(size) {
  perPage.value = size
  load({ resetPage: true })
}

function clearExamFocus() {
  filters.value.examination_id = ''
  load({ resetPage: true })
}

async function openRegister(options = {}) {
  const examId = options.examination_id || filters.value.examination_id || ''
  const mode = options.mode || 'open'
  form.value = {
    ...emptyForm(),
    mode,
    course_id: academic.value.courses[0]?.id || '',
    session_id: academic.value.sessions.find((s) => s.is_current)?.id || academic.value.sessions[0]?.id || '',
    semester_id: academic.value.semesters[0]?.id || '',
    examination_id: examId || examinations.value[0]?.id || '',
    import_course_id: academic.value.courses[0]?.id || '',
    import_session_id: academic.value.sessions.find((s) => s.is_current)?.id || academic.value.sessions[0]?.id || '',
  }
  checkedCandidateIds.value = []
  await Promise.all([
    loadCandidates(),
    loadRegisteredIds(form.value.mode === 'open' ? form.value.examination_id : ''),
  ])
  modal.value = 'register'
}

watch(
  () => [form.value.mode, form.value.examination_id],
  ([mode, examId]) => {
    if (modal.value !== 'register') return
    if (mode === 'open' && examId) loadRegisteredIds(examId)
    else registeredIds.value = []
  },
)

function onSearchCandidates(q) {
  clearTimeout(candidateSearchTimer.value)
  candidateSearchTimer.value = setTimeout(() => loadCandidates(q), 220)
}

async function importFromCourse() {
  if (!form.value.import_course_id || !form.value.import_session_id) return
  saving.value = true
  error.value = ''
  try {
    const payload = await api.registrations(collegeId.value, {
      mode: 'course',
      course_id: form.value.import_course_id,
      session_id: form.value.import_session_id,
      status: 'registered',
      per_page: 100,
    })
    const ids = (payload.data || [])
      .map((r) => r.candidate_id || r.candidate?.id)
      .filter((id) => id && !registeredIds.value.includes(id))
    const merged = new Set([...checkedCandidateIds.value, ...ids])
    checkedCandidateIds.value = [...merged]
    notice.value = `Added ${ids.length} from course sitting to selection.`
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function applyQueryDeepLink() {
  const params = new URLSearchParams(window.location.search)
  const examId = params.get('examination_id') || ''
  const openModal = params.get('register') === '1'
  if (examId) {
    filters.value.examination_id = examId
    filters.value.mode = 'open'
    filters.value.status = filters.value.status || 'registered'
  }
  if (examId || openModal) {
    window.history.replaceState(window.history.state, '', window.location.pathname)
  }
  return { examId, openModal }
}

async function saveBulk() {
  if (!checkedCandidateIds.value.length) {
    error.value = 'Select at least one candidate who is not already registered.'
    return
  }
  if (form.value.mode === 'course' && (!form.value.course_id || !form.value.session_id)) {
    error.value = 'Course sitting needs a course and session.'
    return
  }
  if (form.value.mode === 'event' && !form.value.label.trim()) {
    error.value = 'Event registration needs a label.'
    return
  }
  if (form.value.mode === 'open' && !form.value.examination_id) {
    error.value = 'Select an examination.'
    return
  }

  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    const payload = await api.bulkRegister(collegeId.value, {
      mode: form.value.mode,
      label: form.value.label.trim() || null,
      examination_id: form.value.mode === 'open' ? form.value.examination_id : null,
      course_id: form.value.mode === 'course' ? form.value.course_id : null,
      session_id: form.value.mode === 'course' ? form.value.session_id : null,
      semester_id: form.value.mode === 'course' ? (form.value.semester_id || null) : null,
      candidate_ids: checkedCandidateIds.value,
    })
    const created = payload.data?.created ?? 0
    const skipped = payload.data?.skipped ?? 0
    const requested = payload.data?.requested ?? checkedCandidateIds.value.length
    modal.value = null
    if (form.value.mode === 'open' && form.value.examination_id) {
      filters.value.examination_id = form.value.examination_id
      filters.value.status = 'registered'
    }
    const bits = [`Added ${created} of ${requested}`]
    if (skipped) bits.push(`${skipped} already registered`)
    notice.value = `${bits.join(' · ')}.`
    await load({ resetPage: true })
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function setStatus(row, status) {
  error.value = ''
  notice.value = ''
  try {
    await api.updateRegistration(collegeId.value, row.id, { status })
    notice.value = status === 'registered'
      ? 'Marked registered.'
      : status === 'dropped'
        ? 'Registration dropped.'
        : `Marked ${status}.`
    await load()
    if (filters.value.examination_id) await loadRegisteredIds(filters.value.examination_id)
  } catch (e) {
    error.value = e.message
  }
}

const columns = computed(() => {
  const cols = [
    {
      key: 'candidate',
      label: 'Candidate',
      exportValue: (row) =>
        `${row.candidate?.candidate_number || ''} · ${row.candidate?.first_name || ''} ${row.candidate?.last_name || ''}`.trim(),
      class: 'row-pin whitespace-nowrap',
      headerClass: 'row-pin',
    },
  ]
  if (!focusedExam.value) {
    cols.push({
      key: 'sitting',
      label: 'Sitting',
      value: (row) => sittingLabel(row),
      class: 'text-[12.5px] text-ink',
    })
  }
  cols.push(
    {
      key: 'type',
      label: 'Type',
      value: (row) => row.candidate?.candidate_type || '—',
      headerClass: 'hidden md:table-cell',
      class: 'hidden md:table-cell text-[12px] capitalize text-muted',
    },
    {
      key: 'status',
      label: 'Status',
      value: (row) => statusLabel(row.status),
    },
  )
  return cols
})

function onNavigate() {
  const { examId, openModal } = applyQueryDeepLink()
  load({ resetPage: true }).then(async () => {
    if (openModal && examId) await openRegister({ examination_id: examId })
  })
}

onMounted(async () => {
  window.addEventListener('popstate', onNavigate)
  window.addEventListener('cbt:navigate', onNavigate)
  try {
    await loadCatalog()
  } catch (e) {
    error.value = e.message
  }
  const { examId, openModal } = applyQueryDeepLink()
  await load()
  if (openModal && examId) await openRegister({ examination_id: examId })
})

onBeforeUnmount(() => {
  window.removeEventListener('popstate', onNavigate)
  window.removeEventListener('cbt:navigate', onNavigate)
  clearTimeout(candidateSearchTimer.value)
})
</script>

<template>
  <div>
    <PageHeader
      title="Registration"
      :description="headerDescription"
      :icon="ClipboardList"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load()">
          <RefreshCw :size="14" /> Refresh
        </button>
        <button
          type="button"
          class="btn btn-secondary"
          :disabled="!collegeId"
          @click="openRegister({ mode: 'course' })"
        >
          Other types
        </button>
        <button
          type="button"
          class="btn btn-primary"
          :disabled="!collegeId"
          @click="openRegister({ mode: 'open', examination_id: filters.examination_id })"
        >
          <Plus :size="14" />
          {{ focusedExam ? 'Add candidates' : 'Register for exam' }}
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>
    <p v-if="notice" class="module-notice">{{ notice }}</p>

    <div v-if="focusedExam" class="reg-focus mb-4">
      <div class="reg-focus__main">
        <Users :size="16" class="reg-focus__icon" />
        <div class="min-w-0">
          <p class="reg-focus__title">{{ focusedExam.title }}</p>
          <p class="reg-focus__meta">
            {{ focusedExam.status || 'exam' }}
            · {{ meta.total ?? 0 }} registered for this exam
          </p>
        </div>
      </div>
      <div class="reg-focus__actions">
        <button
          type="button"
          class="btn btn-sm btn-primary"
          @click="openRegister({ mode: 'open', examination_id: focusedExam.id })"
        >
          <Plus :size="14" /> Add candidates
        </button>
        <button type="button" class="btn btn-sm btn-secondary" @click="clearExamFocus">
          Clear exam filter
        </button>
      </div>
    </div>

    <DataTable
      :title="tableTitle"
      :hint="pageHint"
      filename="registrations"
      :columns="columns"
      :rows="rows"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      :selects="filterSelects"
      search-placeholder="Search candidate number, name or email"
      :empty-title="focusedExam ? 'No candidates registered yet' : 'No registrations yet'"
      :empty-description="focusedExam
        ? 'Register candidates for this examination so the centre can admit them.'
        : 'Start by registering candidates for an examination.'"
      :server-meta="meta"
      @search="setFilter('q', $event)"
      @filter="setFilter"
      @page-change="goToPage"
      @per-page-change="changePerPage"
    >
      <template #cell-candidate="{ row }">
        <div class="flex items-center gap-2.5">
          <RowActions :menu-id="row.id" :label="row.candidate?.candidate_number || row.id" :items="actions(row)" />
          <span class="min-w-0">
            <span class="block font-mono text-[12.5px] font-semibold text-ink">
              {{ row.candidate?.candidate_number || '—' }}
            </span>
            <span class="mt-0.5 block text-[12px] text-muted">
              {{ row.candidate?.first_name }} {{ row.candidate?.last_name }}
            </span>
          </span>
        </div>
      </template>
      <template #cell-status="{ row }">
        <span
          class="status-pill"
          :class="{
            'pill-ok': row.status === 'registered',
            'pill-warn': row.status === 'blocked',
            'pill-slate': row.status === 'dropped' || row.status === 'completed',
          }"
        >
          {{ statusLabel(row.status) }}
        </span>
      </template>
    </DataTable>

    <AppModal
      :open="modal === 'register'"
      :title="form.mode === 'open' ? 'Register for examination' : 'Register candidates'"
      :subtitle="form.mode === 'open'
        ? 'Choose the paper, then select who should sit it.'
        : 'Course sittings and events stay available for non-exam lists.'"
      size="lg"
      @close="modal = null"
    >
      <RegisterCandidatesForm
        :form="form"
        v-model:selected-ids="checkedCandidateIds"
        :candidates="candidates"
        :examinations="examinations"
        :academic="academic"
        :registered-ids="registeredIds"
        :show-kind-select="true"
        :exam-only="false"
        :lock-examination="Boolean(filters.examination_id && form.mode === 'open' && form.examination_id === filters.examination_id)"
        @search-candidates="onSearchCandidates"
        @import-course="importFromCourse"
        @submit="saveBulk"
      />
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="modal = null">Cancel</button>
        <button type="submit" form="registration-form" class="btn btn-primary" :disabled="saving || !checkedCandidateIds.length">
          {{ saving ? 'Registering…' : (form.mode === 'open' ? 'Register candidates' : 'Register') }}
        </button>
      </template>
    </AppModal>
  </div>
</template>

<style scoped>
.reg-focus {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem 1rem;
  padding: 0.85rem 1rem;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: color-mix(in srgb, var(--canvas) 70%, transparent);
}
.reg-focus__main {
  display: flex;
  align-items: flex-start;
  gap: 0.65rem;
  min-width: 0;
}
.reg-focus__icon {
  margin-top: 0.15rem;
  color: var(--muted);
  flex-shrink: 0;
}
.reg-focus__title {
  margin: 0;
  font-size: 13.5px;
  font-weight: 700;
  color: var(--ink);
}
.reg-focus__meta {
  margin: 0.15rem 0 0;
  font-size: 12px;
  color: var(--muted);
  text-transform: capitalize;
}
.reg-focus__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
}
</style>
