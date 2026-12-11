<script setup>
import { computed, onMounted, ref } from 'vue'
import { Download, Pencil, Plus, Power, RefreshCw, Trash2, Upload, Users } from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import RowActions from './RowActions.vue'

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const error = ref('')
const notice = ref('')
const saving = ref(false)
const candidates = ref([])
const academic = ref({ programmes: [], departments: [], levels: [], sessions: [], courses: [], semesters: [] })
const filters = ref({ q: '', status: '', programme_id: '', candidate_type: '' })
const page = ref(1)
const perPage = ref(15)
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })
const modal = ref(null)
const form = ref(emptyForm())
const importFile = ref(null)
const selected = ref(null)
const CANDIDATE_TYPES = [
  { value: 'student', label: 'Student' },
  { value: 'staff', label: 'Staff' },
  { value: 'applicant', label: 'Applicant' },
  { value: 'external', label: 'External' },
]

function emptyForm() {
  return {
    candidate_number: '',
    first_name: '',
    last_name: '',
    other_names: '',
    email: '',
    phone: '',
    status: 'active',
    candidate_type: 'student',
    programme_id: '',
    department_id: '',
    level_id: '',
    entry_session_id: '',
  }
}

const programmeSelects = computed(() => [
  {
    key: 'programme_id',
    label: 'Programme',
    options: (academic.value.programmes || []).map((p) => ({ value: p.id, label: `${p.code} · ${p.name}` })),
  },
  {
    key: 'candidate_type',
    label: 'Type',
    options: CANDIDATE_TYPES.map((t) => ({ value: t.value, label: t.label })),
  },
  {
    key: 'status',
    label: 'Status',
    options: [
      { value: 'active', label: 'Active' },
      { value: 'inactive', label: 'Inactive' },
      { value: 'suspended', label: 'Suspended' },
      { value: 'graduated', label: 'Graduated' },
    ],
  },
])

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return '0 candidates'
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

function candidateActions(row) {
  const active = row.status === 'active'
  return [
    {
      key: 'edit',
      label: 'Edit candidate',
      icon: Pencil,
      onSelect: () => openEdit(row),
    },
    {
      key: active ? 'disable' : 'enable',
      label: active ? 'Disable candidate' : 'Enable candidate',
      icon: Power,
      danger: active,
      onSelect: () => setStatus(row, active ? 'inactive' : 'active'),
    },
    {
      key: 'delete',
      label: 'Delete candidate',
      icon: Trash2,
      danger: true,
      onSelect: () => openDelete(row),
    },
  ]
}

async function load(options = { resetPage: false }) {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    candidates.value = []
    loading.value = false
    return
  }
  if (options.resetPage) page.value = 1
  try {
    const [candidatePayload, academicPayload] = await Promise.all([
      api.candidates(collegeId.value, {
        ...filters.value,
        page: page.value,
        per_page: perPage.value,
      }),
      api.academic(collegeId.value, { options: 1 }),
    ])
    candidates.value = candidatePayload.data || []
    meta.value = candidatePayload.meta || meta.value
    page.value = meta.value.current_page || page.value
    academic.value = academicPayload.data || academic.value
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

function openCreate() {
  selected.value = null
  form.value = {
    ...emptyForm(),
    programme_id: academic.value.programmes[0]?.id || '',
    department_id: academic.value.departments[0]?.id || '',
    level_id: academic.value.levels[0]?.id || '',
    entry_session_id: academic.value.sessions.find((s) => s.is_current)?.id || academic.value.sessions[0]?.id || '',
  }
  modal.value = 'create'
}

function openEdit(row) {
  selected.value = row
  form.value = {
    candidate_number: row.candidate_number,
    first_name: row.first_name,
    last_name: row.last_name,
    other_names: row.other_names || '',
    email: row.email || '',
    phone: row.phone || '',
    status: row.status || 'active',
    candidate_type: row.candidate_type || 'student',
    programme_id: row.programme_id || '',
    department_id: row.department_id || '',
    level_id: row.level_id || '',
    entry_session_id: row.entry_session_id || '',
  }
  modal.value = 'edit'
}

function openDelete(row) {
  selected.value = row
  modal.value = 'delete'
}

function closeModal() {
  if (saving.value) return
  modal.value = null
  selected.value = null
}

async function setStatus(row, status) {
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    await api.updateCandidate(collegeId.value, row.id, {
      first_name: row.first_name,
      last_name: row.last_name,
      other_names: row.other_names || null,
      email: row.email || null,
      phone: row.phone || null,
      gender: row.gender || null,
      candidate_type: row.candidate_type || 'student',
      status,
      programme_id: row.programme_id || null,
      department_id: row.department_id || null,
      level_id: row.level_id || null,
      entry_session_id: row.entry_session_id || null,
    })
    notice.value = status === 'active' ? `Enabled ${row.candidate_number}.` : `Disabled ${row.candidate_number}.`
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function confirmDelete() {
  if (!selected.value) return
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    await api.deleteCandidate(collegeId.value, selected.value.id)
    notice.value = `Deleted ${selected.value.candidate_number}.`
    modal.value = null
    selected.value = null
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function openImport() {
  importFile.value = null
  form.value = {
    programme_id: academic.value.programmes[0]?.id || '',
    department_id: academic.value.departments[0]?.id || '',
    level_id: academic.value.levels[0]?.id || '',
    entry_session_id: academic.value.sessions.find((s) => s.is_current)?.id || '',
  }
  modal.value = 'import'
}

async function downloadImportTemplate() {
  error.value = ''
  try {
    const { blob, filename } = await api.candidateImportTemplate(collegeId.value)
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = filename
    a.click()
    URL.revokeObjectURL(url)
  } catch (e) {
    error.value = e.message
  }
}

async function exportCsv() {
  error.value = ''
  try {
    const { blob, filename } = await api.exportCandidates(collegeId.value, {
      q: filters.value.q || undefined,
      status: filters.value.status || undefined,
      programme_id: filters.value.programme_id || undefined,
      candidate_type: filters.value.candidate_type || undefined,
    })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = filename
    a.click()
    URL.revokeObjectURL(url)
    notice.value = 'CSV export downloaded.'
  } catch (e) {
    error.value = e.message
  }
}

function candidateBody() {
  const body = {
    candidate_number: form.value.candidate_number,
    first_name: form.value.first_name,
    last_name: form.value.last_name,
    other_names: form.value.other_names || null,
    phone: form.value.phone || null,
    status: form.value.status || 'active',
    candidate_type: form.value.candidate_type || 'student',
    programme_id: form.value.programme_id || null,
    department_id: form.value.department_id || null,
    level_id: form.value.level_id || null,
    entry_session_id: form.value.entry_session_id || null,
  }
  if (modal.value === 'edit') {
    body.email = form.value.email || null
  }
  return body
}

async function saveCandidate() {
  saving.value = true
  error.value = ''
  try {
    const body = candidateBody()
    if (modal.value === 'create') {
      await api.createCandidate(collegeId.value, body)
    } else if (modal.value === 'edit' && selected.value) {
      await api.updateCandidate(collegeId.value, selected.value.id, body)
    }
    modal.value = null
    selected.value = null
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function runImport() {
  if (!importFile.value) {
    error.value = 'Choose a CSV file first.'
    return
  }
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    const body = new FormData()
    body.append('file', importFile.value)
    if (form.value.programme_id) body.append('programme_id', form.value.programme_id)
    if (form.value.department_id) body.append('department_id', form.value.department_id)
    if (form.value.level_id) body.append('level_id', form.value.level_id)
    if (form.value.entry_session_id) body.append('entry_session_id', form.value.entry_session_id)
    const result = await api.importCandidates(collegeId.value, body)
    modal.value = null
    await load()
    notice.value = `Import complete: ${result.data.created} created, ${result.data.updated} updated, ${result.data.skipped.length} skipped.`
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function onFileChange(event) {
  importFile.value = event.target.files?.[0] || null
}

function typeLabel(value) {
  return CANDIDATE_TYPES.find((t) => t.value === value)?.label || value || '—'
}

const columns = [
  {
    key: 'candidate',
    label: 'Candidate',
    exportValue: (row) =>
      `${row.candidate_number} · ${row.first_name} ${row.last_name}`.trim(),
    class: 'row-pin whitespace-nowrap',
    headerClass: 'row-pin',
  },
  {
    key: 'candidate_type',
    label: 'Type',
    value: (row) => typeLabel(row.candidate_type),
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12px] capitalize text-muted',
  },
  {
    key: 'programme',
    label: 'Programme',
    value: (row) => row.programme?.code || '—',
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12px] text-muted',
  },
  {
    key: 'level',
    label: 'Level',
    value: (row) => row.level?.code || '—',
    class: 'text-[12px] text-muted',
  },
  { key: 'status', label: 'Status', value: (row) => row.status },
]
</script>

<template>
  <div>
    <PageHeader
      title="Candidates"
      description="People directory for this college — create, import, and maintain candidate records. Map them to papers from Exams."
      :icon="Users"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load">
          <RefreshCw :size="14" /> Refresh
        </button>
        <button type="button" class="btn btn-secondary" :disabled="!collegeId" @click="exportCsv">
          <Download :size="14" /> Export CSV
        </button>
        <button type="button" class="btn btn-secondary" :disabled="!collegeId" @click="openImport">
          <Upload :size="14" /> Import CSV
        </button>
        <button type="button" class="btn btn-primary" :disabled="!collegeId" @click="openCreate">
          <Plus :size="14" /> Add candidate
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>
    <p v-if="notice" class="module-notice">{{ notice }}</p>

    <DataTable
      title="Candidates"
      :hint="pageHint"
      filename="candidates"
      :columns="columns"
      :rows="candidates"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      :selects="programmeSelects"
      search-placeholder="Search candidate number, name or email"
      empty-title="No candidates yet"
      empty-description="Add manually or import candidates from a CSV file."
      :server-meta="meta"
      @search="setFilter('q', $event)"
      @filter="setFilter"
      @page-change="goToPage"
      @per-page-change="changePerPage"
      @row-click="openEdit"
    >
      <template #cell-candidate="{ row }">
        <div class="flex items-center gap-2.5">
          <RowActions :menu-id="row.id" :label="row.candidate_number" :items="candidateActions(row)" />
          <span class="min-w-0">
            <span class="block font-mono text-[12.5px] font-semibold text-ink">{{ row.candidate_number }}</span>
            <span class="mt-0.5 block text-[12px] text-muted">
              {{ row.first_name }} {{ row.last_name }}
            </span>
          </span>
        </div>
      </template>
      <template #cell-status="{ row }">
        <span class="status-pill" :class="row.status === 'active' ? 'pill-ok' : 'pill-warn'">
          {{ row.status }}
        </span>
      </template>
    </DataTable>

    <AppModal
      :open="modal === 'create' || modal === 'edit'"
      :title="modal === 'create' ? 'Add candidate' : 'Edit candidate'"
      @close="closeModal"
    >
      <form id="candidate-form" class="stack-form" @submit.prevent="saveCandidate">
        <div class="form-row form-row--2">
          <label>
            Candidate number
            <input
              v-model="form.candidate_number"
              class="control"
              required
              :disabled="modal === 'edit'"
              placeholder="e.g. CBT/2026/001"
            />
          </label>
          <label>
            Candidate type
            <select v-select2 v-model="form.candidate_type" class="control">
              <option v-for="t in CANDIDATE_TYPES" :key="t.value" :value="t.value">{{ t.label }}</option>
            </select>
          </label>
        </div>
        <div class="form-row">
          <label>
            First name
            <input v-model="form.first_name" class="control" required placeholder="First name" />
          </label>
          <label>
            Surname
            <input v-model="form.last_name" class="control" required placeholder="Surname" />
          </label>
          <label>
            Other names
            <input v-model="form.other_names" class="control" placeholder="Other names" />
          </label>
        </div>
        <div class="form-row form-row--2">
          <label>
            Programme
            <select v-select2 v-model="form.programme_id" class="control">
              <option value="">—</option>
              <option v-for="p in academic.programmes" :key="p.id" :value="p.id">{{ p.code }} · {{ p.name }}</option>
            </select>
          </label>
          <label>
            Department
            <select v-select2 v-model="form.department_id" class="control">
              <option value="">—</option>
              <option v-for="d in academic.departments" :key="d.id" :value="d.id">{{ d.code }} · {{ d.name }}</option>
            </select>
          </label>
        </div>
        <div class="form-row form-row--2">
          <label>
            Level
            <select v-select2 v-model="form.level_id" class="control">
              <option value="">—</option>
              <option v-for="l in academic.levels" :key="l.id" :value="l.id">{{ l.code }} · {{ l.name }}</option>
            </select>
          </label>
          <label>
            Status
            <select v-select2 v-model="form.status" class="control">
              <option value="active">active</option>
              <option value="inactive">inactive</option>
              <option value="suspended">suspended</option>
              <option value="graduated">graduated</option>
              <option value="withdrawn">withdrawn</option>
            </select>
          </label>
        </div>
        <div v-if="modal === 'edit'" class="form-row form-row--2">
          <label>
            Email
            <input v-model="form.email" class="control" type="email" placeholder="name@example.com" />
          </label>
          <label>
            Phone
            <input v-model="form.phone" class="control" placeholder="Phone" />
          </label>
        </div>
      </form>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="closeModal">Cancel</button>
        <button type="submit" form="candidate-form" class="btn btn-primary" :disabled="saving">
          {{ saving ? 'Saving…' : 'Save' }}
        </button>
      </template>
    </AppModal>

    <AppModal
      :open="modal === 'delete'"
      title="Delete candidate"
      size="sm"
      danger
      @close="closeModal"
    >
      <p class="modal-copy">
        Delete <b>{{ selected?.candidate_number }}</b>
        <template v-if="selected"> · {{ selected.first_name }} {{ selected.last_name }}</template>?
        Their registrations will also be removed. This cannot be undone.
      </p>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="closeModal">Cancel</button>
        <button type="button" class="btn btn-danger" :disabled="saving" @click="confirmDelete">
          {{ saving ? 'Deleting…' : 'Delete' }}
        </button>
      </template>
    </AppModal>

    <AppModal :open="modal === 'import'" title="Import candidates (CSV)" @close="modal = null">
      <div class="stack-form">
        <p class="modal-copy">
          Download the template, fill it in Excel, then save as CSV and upload.
        </p>
        <label>
          CSV file
          <input type="file" accept=".csv,text/csv" class="control" @change="onFileChange" />
        </label>
        <label>
          Programme
          <select v-select2 v-model="form.programme_id" class="control">
            <option value="">—</option>
            <option v-for="p in academic.programmes" :key="p.id" :value="p.id">{{ p.code }}</option>
          </select>
        </label>
        <label>
          Level
          <select v-select2 v-model="form.level_id" class="control">
            <option value="">—</option>
            <option v-for="l in academic.levels" :key="l.id" :value="l.id">{{ l.code }}</option>
          </select>
        </label>
      </div>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="downloadImportTemplate">
          <Download :size="14" /> Download template
        </button>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="modal = null">Cancel</button>
        <button type="button" class="btn btn-primary" :disabled="saving" @click="runImport">
          {{ saving ? 'Importing…' : 'Import' }}
        </button>
      </template>
    </AppModal>

  </div>
</template>