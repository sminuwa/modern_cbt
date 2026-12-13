<script setup>
import { computed, onMounted, ref } from 'vue'
import { Library, Pencil, Plus, RefreshCw, Trash2 } from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import RowActions from './RowActions.vue'

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const error = ref('')
const saving = ref(false)
const banks = ref([])
const academic = ref({ courses: [], departments: [] })
const filters = ref({ q: '' })
const page = ref(1)
const perPage = ref(15)
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })
const modal = ref(null)
const selected = ref(null)
const form = ref({})

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return '0 banks'
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

function rowActions(row) {
  return [
    {
      key: 'edit',
      label: 'Edit bank',
      icon: Pencil,
      onSelect: () => openEdit(row),
    },
    {
      key: 'delete',
      label: 'Delete bank',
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
    banks.value = []
    loading.value = false
    return
  }
  if (options.resetPage) page.value = 1
  try {
    const [bankPayload, academicPayload] = await Promise.all([
      api.questionBanks(collegeId.value, {
        q: filters.value.q,
        page: page.value,
        per_page: perPage.value,
      }),
      api.academic(collegeId.value, { options: 1 }),
    ])
    banks.value = bankPayload.data || []
    meta.value = bankPayload.meta || meta.value
    page.value = meta.value.current_page || page.value
    academic.value = academicPayload.data || academic.value
  } catch (e) {
    error.value = e.message
  } finally {
    loading.value = false
  }
}

onMounted(load)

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

function emptyForm() {
  return {
    name: '',
    description: '',
    department_id: academic.value.departments[0]?.id || '',
    course_id: academic.value.courses[0]?.id || '',
    status: 'active',
  }
}

function openCreate() {
  selected.value = null
  form.value = emptyForm()
  modal.value = 'create'
}

function openEdit(row) {
  selected.value = row
  form.value = {
    name: row.name || '',
    description: row.description || '',
    department_id: row.department_id || '',
    course_id: row.course_id || '',
    status: row.status || 'active',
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

async function save() {
  saving.value = true
  error.value = ''
  try {
    const body = {
      ...form.value,
      department_id: form.value.department_id || null,
      course_id: form.value.course_id || null,
    }
    if (modal.value === 'edit' && selected.value) {
      await api.updateQuestionBank(collegeId.value, selected.value.id, body)
    } else {
      await api.createQuestionBank(collegeId.value, body)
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

async function confirmDelete() {
  if (!selected.value) return
  saving.value = true
  error.value = ''
  try {
    await api.deleteQuestionBank(collegeId.value, selected.value.id)
    modal.value = null
    selected.value = null
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function courseLabel(id) {
  const course = academic.value.courses?.find((c) => c.id === id)
  return course ? `${course.code}` : '—'
}

function departmentLabel(id) {
  const dept = academic.value.departments?.find((d) => d.id === id)
  return dept ? `${dept.code}` : '—'
}

function setFilter(key, value) {
  if (key === 'q') filters.value.q = value
  load({ resetPage: true })
}

const columns = [
  {
    key: 'bank',
    label: 'Bank',
    exportValue: (row) => row.name,
  },
  {
    key: 'department',
    label: 'Department',
    value: (row) => departmentLabel(row.department_id),
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12px] text-muted',
  },
  {
    key: 'course',
    label: 'Course',
    value: (row) => courseLabel(row.course_id),
    headerClass: 'hidden lg:table-cell',
    class: 'hidden lg:table-cell text-[12px] text-muted',
  },
  {
    key: 'questions_count',
    label: 'Questions',
    value: (row) => row.questions_count ?? 0,
    class: 'text-[12px] text-muted',
  },
  { key: 'status', label: 'Status', value: (row) => row.status },
]
</script>

<template>
  <div>
    <PageHeader
      title="Banks"
      description="Create and manage institutional question banks by department and course."
      :icon="Library"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load">
          <RefreshCw :size="14" /> Refresh
        </button>
        <button type="button" class="btn btn-primary" :disabled="!collegeId" @click="openCreate">
          <Plus :size="14" /> Add bank
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <DataTable
      title="Question banks"
      :hint="pageHint"
      filename="question-banks"
      :columns="columns"
      :rows="banks"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      search-placeholder="Search banks"
      empty-title="No banks yet"
      empty-description="Create a bank before authoring questions."
      search-mode="server"
      :server-meta="meta"
      @search="setFilter('q', $event)"
      @page-change="goToPage"
      @per-page-change="changePerPage"
      @row-click="openEdit"
    >
      <template #cell-bank="{ row }">
        <div class="flex items-center gap-2.5">
          <RowActions :menu-id="row.id" :label="row.name" :items="rowActions(row)" />
          <span class="text-[12.5px] font-semibold text-ink">{{ row.name }}</span>
        </div>
      </template>
      <template #cell-status="{ row }">
        <span class="status-pill" :class="row.status === 'active' ? 'pill-ok' : 'pill-slate'">
          {{ row.status }}
        </span>
      </template>
    </DataTable>

    <AppModal
      :open="modal === 'create' || modal === 'edit'"
      :title="modal === 'edit' ? 'Edit question bank' : 'Create question bank'"
      @close="closeModal"
    >
      <form id="bank-form" class="stack-form" @submit.prevent="save">
        <label>
          Name
          <input v-model="form.name" class="control" required placeholder="Bank name" />
        </label>
        <label>
          Description
          <textarea v-model="form.description" class="control" rows="3" placeholder="Optional description of this bank" />
        </label>
        <label>
          Department
          <select v-select2 v-model="form.department_id" class="control">
            <option value="">—</option>
            <option v-for="d in academic.departments" :key="d.id" :value="d.id">{{ d.code }} · {{ d.name }}</option>
          </select>
        </label>
        <label>
          Course
          <select v-select2 v-model="form.course_id" class="control">
            <option value="">—</option>
            <option v-for="c in academic.courses" :key="c.id" :value="c.id">{{ c.code }} · {{ c.name }}</option>
          </select>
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
        <button type="submit" form="bank-form" class="btn btn-primary" :disabled="saving">
          {{ saving ? 'Saving…' : modal === 'edit' ? 'Save changes' : 'Create' }}
        </button>
      </template>
    </AppModal>

    <AppModal
      :open="modal === 'delete'"
      title="Delete question bank"
      size="sm"
      danger
      @close="closeModal"
    >
      <p class="modal-copy">
        Delete bank <b>{{ selected?.name }}</b>?
        Topics under this bank will also be removed. Banks with questions cannot be deleted.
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
