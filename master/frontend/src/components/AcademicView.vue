<script setup>
import { computed, onMounted, ref, watch } from 'vue'
import { GraduationCap, Pencil, Plus, RefreshCw, Trash2 } from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import RowActions from './RowActions.vue'

const ENTITIES = {
  faculties: {
    title: 'Faculties',
    singular: 'faculty',
    description: 'Top-level academic units that group departments.',
    create: (collegeId, body) => api.createFaculty(collegeId, body),
    update: (collegeId, id, body) => api.updateFaculty(collegeId, id, body),
    remove: (collegeId, id) => api.deleteFaculty(collegeId, id),
  },
  departments: {
    title: 'Departments',
    singular: 'department',
    description: 'Teaching departments within faculties.',
    create: (collegeId, body) => api.createDepartment(collegeId, body),
    update: (collegeId, id, body) => api.updateDepartment(collegeId, id, body),
    remove: (collegeId, id) => api.deleteDepartment(collegeId, id),
  },
  programmes: {
    title: 'Programmes',
    singular: 'programme',
    description: 'Award programmes offered by departments.',
    create: (collegeId, body) => api.createProgramme(collegeId, body),
    update: (collegeId, id, body) => api.updateProgramme(collegeId, id, body),
    remove: (collegeId, id) => api.deleteProgramme(collegeId, id),
  },
  courses: {
    title: 'Courses',
    singular: 'course',
    description: 'Course units linked to programmes, levels and semesters.',
    create: (collegeId, body) => api.createCourse(collegeId, body),
    update: (collegeId, id, body) => api.updateCourse(collegeId, id, body),
    remove: (collegeId, id) => api.deleteCourse(collegeId, id),
  },
  sessions: {
    title: 'Sessions',
    singular: 'session',
    description: 'Academic sessions / years for enrolment and exams.',
    create: (collegeId, body) => api.createSession(collegeId, body),
    update: (collegeId, id, body) => api.updateSession(collegeId, id, body),
    remove: (collegeId, id) => api.deleteSession(collegeId, id),
  },
  semesters: {
    title: 'Semesters',
    singular: 'semester',
    description: 'Teaching periods within a session, e.g. First / Second semester.',
    create: (collegeId, body) => api.createSemester(collegeId, body),
    update: (collegeId, id, body) => api.updateSemester(collegeId, id, body),
    remove: (collegeId, id) => api.deleteSemester(collegeId, id),
  },
  levels: {
    title: 'Levels',
    singular: 'level',
    description: 'Academic levels such as ND1, ND2, HND1.',
    create: (collegeId, body) => api.createLevel(collegeId, body),
    update: (collegeId, id, body) => api.updateLevel(collegeId, id, body),
    remove: (collegeId, id) => api.deleteLevel(collegeId, id),
  },
}

const props = defineProps({
  entity: { type: String, required: true },
})

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const error = ref('')
const saving = ref(false)
const catalog = ref(emptyCatalog())
const rows = ref([])
const filters = ref({ q: '' })
const page = ref(1)
const perPage = ref(15)
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })
const modal = ref(null)
const form = ref({})
const selected = ref(null)

const entityMeta = computed(() => ENTITIES[props.entity] || ENTITIES.departments)

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return `0 records`
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

function emptyCatalog() {
  return {
    faculties: [],
    schools: [],
    departments: [],
    programmes: [],
    sessions: [],
    semesters: [],
    levels: [],
    courses: [],
  }
}

function rowActions(row) {
  return [
    {
      key: 'edit',
      label: `Edit ${entityMeta.value.singular}`,
      icon: Pencil,
      onSelect: () => openEdit(row),
    },
    {
      key: 'delete',
      label: `Delete ${entityMeta.value.singular}`,
      icon: Trash2,
      danger: true,
      onSelect: () => openDelete(row),
    },
  ]
}

async function loadCatalog() {
  if (!collegeId.value) return
  const payload = await api.academic(collegeId.value, { options: 1 })
  catalog.value = { ...emptyCatalog(), ...payload.data }
}

async function load(options = { resetPage: false }) {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    rows.value = []
    catalog.value = emptyCatalog()
    loading.value = false
    return
  }
  if (options.resetPage) page.value = 1
  try {
    const entityPayload = await api.academicEntity(collegeId.value, props.entity, {
      q: filters.value.q,
      page: page.value,
      per_page: perPage.value,
    })
    rows.value = entityPayload.data || []
    meta.value = entityPayload.meta || meta.value
    page.value = meta.value.current_page || page.value
  } catch (e) {
    error.value = e.message
  } finally {
    loading.value = false
  }
}

onMounted(async () => {
  await loadCatalog()
  await load()
})
watch(() => props.entity, async () => {
  filters.value.q = ''
  modal.value = null
  selected.value = null
  page.value = 1
  await loadCatalog()
  await load()
})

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
  form.value = defaultForm(props.entity)
  modal.value = 'create'
}

function openEdit(row) {
  selected.value = row
  form.value = formFromRow(props.entity, row)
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

function defaultForm(kind) {
  if (kind === 'courses') {
    return {
      code: '',
      name: '',
      department_id: catalog.value.departments[0]?.id || '',
      programme_id: catalog.value.programmes[0]?.id || '',
      level_id: catalog.value.levels[0]?.id || '',
      semester_id: catalog.value.semesters[0]?.id || '',
      credit_units: 3,
      status: 'active',
    }
  }
  if (kind === 'programmes') {
    return {
      code: '',
      name: '',
      department_id: catalog.value.departments[0]?.id || '',
      award: 'ND',
      duration_years: 2,
      status: 'active',
    }
  }
  if (kind === 'departments') {
    return {
      code: '',
      name: '',
      faculty_id: catalog.value.faculties[0]?.id || '',
      status: 'active',
    }
  }
  if (kind === 'sessions') {
    return { code: '', name: '', is_current: true, status: 'active' }
  }
  if (kind === 'levels') {
    return { code: '', name: '', sequence: 100, status: 'active' }
  }
  if (kind === 'semesters') {
    return { name: '', sequence: 1, status: 'active' }
  }
  if (kind === 'faculties') {
    return { name: '', status: 'active' }
  }
  return { code: '', name: '', status: 'active' }
}

function formFromRow(kind, row) {
  if (kind === 'faculties') {
    return {
      name: row.name || '',
      status: row.status || 'active',
    }
  }
  if (kind === 'semesters') {
    return {
      name: row.name || '',
      sequence: row.sequence ?? 1,
      status: row.status || 'active',
    }
  }
  const base = {
    code: row.code || '',
    name: row.name || '',
    status: row.status || 'active',
  }
  if (kind === 'courses') {
    return {
      ...base,
      department_id: row.department_id || '',
      programme_id: row.programme_id || '',
      level_id: row.level_id || '',
      semester_id: row.semester_id || '',
      credit_units: row.credit_units ?? 3,
    }
  }
  if (kind === 'programmes') {
    return {
      ...base,
      department_id: row.department_id || '',
      award: row.award || '',
      duration_years: row.duration_years ?? 2,
    }
  }
  if (kind === 'departments') {
    return {
      ...base,
      faculty_id: row.faculty_id || '',
    }
  }
  if (kind === 'sessions') {
    return {
      ...base,
      is_current: !!row.is_current,
    }
  }
  if (kind === 'levels') {
    return {
      ...base,
      sequence: row.sequence ?? 100,
    }
  }
  return base
}

async function save() {
  saving.value = true
  error.value = ''
  try {
    const body = { ...form.value }
    if (modal.value === 'edit' && selected.value) {
      await entityMeta.value.update(collegeId.value, selected.value.id, body)
    } else {
      await entityMeta.value.create(collegeId.value, body)
    }
    modal.value = null
    selected.value = null
    await load()
    await loadCatalog()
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
  try {
    await entityMeta.value.remove(collegeId.value, selected.value.id)
    modal.value = null
    selected.value = null
    await load()
    await loadCatalog()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function setFilter(key, value) {
  if (key === 'q') filters.value.q = value
  load({ resetPage: true })
}

function extraLabel(row) {
  if (props.entity === 'programmes' && row.award) return row.award
  if (props.entity === 'courses' && row.credit_units != null) return `${row.credit_units} CU`
  if (props.entity === 'levels' && row.sequence != null) return `Seq ${row.sequence}`
  if (props.entity === 'semesters' && row.sequence != null) return `Seq ${row.sequence}`
  if (props.entity === 'sessions' && row.is_current) return 'Current'
  return ''
}

const usesCode = computed(() => !['faculties', 'semesters'].includes(props.entity))

const columns = computed(() => {
  const cols = []
  if (usesCode.value) {
    cols.push({ key: 'code', label: 'Code', class: 'font-mono font-semibold' })
    cols.push({ key: 'name', label: 'Name' })
  } else if (props.entity === 'semesters') {
    cols.push({ key: 'name', label: 'Semester' })
  } else {
    cols.push({ key: 'name', label: 'Faculty' })
  }
  cols.push(
    {
      key: 'details',
      label: 'Details',
      value: (row) => extraLabel(row) || '—',
      headerClass: 'hidden md:table-cell',
      class: 'hidden md:table-cell text-muted text-[12px]',
    },
    {
      key: 'status',
      label: 'Status',
      exportValue: (row) => (row.is_current ? 'current' : row.status || 'active'),
    },
  )
  return cols
})
</script>

<template>
  <div>
    <PageHeader
      :title="entityMeta.title"
      :description="entityMeta.description"
      :icon="GraduationCap"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load">
          <RefreshCw :size="14" /> Refresh
        </button>
        <button type="button" class="btn btn-primary" :disabled="!collegeId" @click="openCreate">
          <Plus :size="14" /> Add {{ entityMeta.singular }}
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <DataTable
      :title="entityMeta.title"
      :hint="pageHint"
      :filename="`academic-${entity}`"
      :columns="columns"
      :rows="rows"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      :search-placeholder="usesCode ? 'Search code or name' : 'Search name'"
      :empty-title="`No ${entityMeta.title.toLowerCase()} yet`"
      :empty-description="`Add the first ${entityMeta.singular} for this college.`"
      search-mode="server"
      :server-meta="meta"
      @search="setFilter('q', $event)"
      @page-change="goToPage"
      @per-page-change="changePerPage"
      @row-click="openEdit"
    >
      <template #cell-code="{ row }">
        <div class="flex items-center gap-2.5">
          <RowActions :menu-id="row.id" :label="row.code" :items="rowActions(row)" />
          <span class="font-mono text-[12.5px] font-semibold text-ink">{{ row.code }}</span>
        </div>
      </template>
      <template #cell-name="{ row }">
        <div v-if="!usesCode" class="flex items-center gap-2.5">
          <RowActions :menu-id="row.id" :label="row.name" :items="rowActions(row)" />
          <span class="text-[12.5px] font-semibold text-ink">{{ row.name }}</span>
        </div>
        <span v-else>{{ row.name }}</span>
      </template>
      <template #cell-status="{ row }">
        <span class="status-pill" :class="row.status === 'active' || row.is_current ? 'pill-ok' : 'pill-slate'">
          {{ row.is_current ? 'current' : (row.status || 'active') }}
        </span>
      </template>
    </DataTable>

    <AppModal
      :open="modal === 'create' || modal === 'edit'"
      :title="modal === 'create' ? `Add ${entityMeta.singular}` : `Edit ${entityMeta.singular}`"
      @close="closeModal"
    >
      <form id="academic-form" class="stack-form" @submit.prevent="save">
        <label v-if="usesCode">
          Code
          <input v-model="form.code" class="control" required :placeholder="`e.g. ${entityMeta.singular} code`" />
        </label>
        <label>Name <input v-model="form.name" class="control" required :placeholder="`${entityMeta.singular} name`" /></label>

        <label v-if="entity === 'departments'">
          Faculty
          <select v-select2 v-model="form.faculty_id" class="control">
            <option value="">—</option>
            <option v-for="f in catalog.faculties" :key="f.id" :value="f.id">{{ f.name }}</option>
          </select>
        </label>

        <label v-if="entity === 'programmes' || entity === 'courses'">
          Department
          <select v-select2 v-model="form.department_id" class="control">
            <option value="">—</option>
            <option v-for="d in catalog.departments" :key="d.id" :value="d.id">{{ d.code }} · {{ d.name }}</option>
          </select>
        </label>

        <label v-if="entity === 'programmes'">
          Award <input v-model="form.award" class="control" placeholder="ND / HND / BSc" />
        </label>
        <label v-if="entity === 'programmes'">
          Duration (years)
          <input v-model.number="form.duration_years" type="number" min="1" max="10" class="control" placeholder="e.g. 4" />
        </label>

        <label v-if="entity === 'courses'">
          Programme
          <select v-select2 v-model="form.programme_id" class="control">
            <option value="">—</option>
            <option v-for="p in catalog.programmes" :key="p.id" :value="p.id">{{ p.code }} · {{ p.name }}</option>
          </select>
        </label>
        <label v-if="entity === 'courses'">
          Level
          <select v-select2 v-model="form.level_id" class="control">
            <option value="">—</option>
            <option v-for="l in catalog.levels" :key="l.id" :value="l.id">{{ l.code }} · {{ l.name }}</option>
          </select>
        </label>
        <label v-if="entity === 'courses'">
          Semester
          <select v-select2 v-model="form.semester_id" class="control">
            <option value="">—</option>
            <option v-for="s in catalog.semesters" :key="s.id" :value="s.id">{{ s.name }}</option>
          </select>
        </label>
        <label v-if="entity === 'courses'">
          Credit units
          <input v-model.number="form.credit_units" class="control" type="number" min="1" max="20" placeholder="e.g. 3" />
        </label>

        <label v-if="entity === 'levels' || entity === 'semesters'">
          Sequence
          <input v-model.number="form.sequence" class="control" type="number" min="1" placeholder="e.g. 1" />
        </label>

        <label v-if="entity === 'sessions'" class="choice">
          <input v-model="form.is_current" type="checkbox" />
          <span>Mark as current session</span>
        </label>

        <label v-if="modal === 'edit'">
          Status
          <select v-select2 v-model="form.status" class="control">
            <option value="active">active</option>
            <option value="inactive">inactive</option>
          </select>
        </label>
      </form>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="closeModal">Cancel</button>
        <button type="submit" form="academic-form" class="btn btn-primary" :disabled="saving">
          {{ saving ? 'Saving…' : modal === 'edit' ? 'Save changes' : 'Create' }}
        </button>
      </template>
    </AppModal>

    <AppModal
      :open="modal === 'delete'"
      :title="`Delete ${entityMeta.singular}`"
      size="sm"
      danger
      @close="closeModal"
    >
      <p class="modal-copy">
        Delete <b>{{ usesCode ? selected?.code : selected?.name }}</b>
        <template v-if="usesCode && selected?.name"> · {{ selected.name }}</template>?
        This cannot be undone.
      </p>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="closeModal">Cancel</button>
        <button type="button" class="btn btn-danger" :disabled="saving" @click="confirmDelete">
          {{ saving ? 'Deleting…' : 'Delete' }}
        </button>
      </template>
    </AppModal>
  </div>
</template>
