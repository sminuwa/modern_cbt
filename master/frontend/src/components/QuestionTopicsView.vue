<script setup>
import { computed, onMounted, ref } from 'vue'
import { Pencil, Plus, RefreshCw, Tags, Trash2 } from 'lucide-vue-next'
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
const topics = ref([])
const academic = ref({ courses: [] })
const filters = ref({ q: '', bank_id: '' })
const page = ref(1)
const perPage = ref(15)
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })
const modal = ref(null)
const selected = ref(null)
const form = ref({})

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return '0 topics'
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

const filterSelects = computed(() => [
  {
    key: 'bank_id',
    label: 'Bank',
    options: banks.value.map((b) => ({ value: b.id, label: b.name })),
  },
])

function rowActions(row) {
  return [
    {
      key: 'edit',
      label: 'Edit topic',
      icon: Pencil,
      onSelect: () => openEdit(row),
    },
    {
      key: 'delete',
      label: 'Delete topic',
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
    topics.value = []
    loading.value = false
    return
  }
  if (options.resetPage) page.value = 1
  try {
    const [topicPayload, bankPayload, academicPayload] = await Promise.all([
      api.questionTopics(collegeId.value, {
        q: filters.value.q,
        bank_id: filters.value.bank_id,
        page: page.value,
        per_page: perPage.value,
      }),
      api.questionBanks(collegeId.value, { options: 1 }),
      api.academic(collegeId.value, { options: 1 }),
    ])
    topics.value = topicPayload.data || []
    meta.value = topicPayload.meta || meta.value
    page.value = meta.value.current_page || page.value
    const bankData = bankPayload.data
    banks.value = bankData?.banks ?? (Array.isArray(bankData) ? bankData : [])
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

function setFilter(key, value) {
  if (key === 'q') filters.value.q = value
  else filters.value[key] = value
  load({ resetPage: true })
}

function emptyForm() {
  return {
    name: '',
    bank_id: filters.value.bank_id || banks.value[0]?.id || '',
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
    bank_id: row.bank_id || '',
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
      bank_id: form.value.bank_id || null,
      course_id: form.value.course_id || null,
    }
    if (modal.value === 'edit' && selected.value) {
      await api.updateQuestionTopic(collegeId.value, selected.value.id, body)
    } else {
      await api.createQuestionTopic(collegeId.value, body)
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
    await api.deleteQuestionTopic(collegeId.value, selected.value.id)
    modal.value = null
    selected.value = null
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function bankLabel(id) {
  const bank = banks.value.find((b) => b.id === id)
  return bank ? bank.name : '—'
}

function courseLabel(id) {
  const course = academic.value.courses?.find((c) => c.id === id)
  return course ? `${course.code}` : '—'
}

const columns = [
  {
    key: 'topic',
    label: 'Topic',
    exportValue: (row) => row.name,
  },
  {
    key: 'bank',
    label: 'Bank',
    value: (row) => bankLabel(row.bank_id),
    class: 'text-[12px] text-muted',
  },
  {
    key: 'course',
    label: 'Course',
    value: (row) => courseLabel(row.course_id),
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12px] text-muted',
  },
  {
    key: 'status',
    label: 'Status',
    value: (row) => row.status || 'active',
  },
]
</script>

<template>
  <div>
    <PageHeader
      title="Topics"
      description="Organize questions into topics within each bank."
      :icon="Tags"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load">
          <RefreshCw :size="14" /> Refresh
        </button>
        <button type="button" class="btn btn-primary" :disabled="!collegeId || !banks.length" @click="openCreate">
          <Plus :size="14" /> Add topic
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <DataTable
      title="Topics"
      :hint="pageHint"
      filename="question-topics"
      :columns="columns"
      :rows="topics"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      :selects="filterSelects"
      search-placeholder="Search topics"
      :empty-title="'No topics yet'"
      :empty-description="banks.length ? 'Add a topic to organise questions.' : 'Create a bank first, then add topics.'"
      search-mode="server"
      :server-meta="meta"
      @search="setFilter('q', $event)"
      @filter="setFilter"
      @page-change="goToPage"
      @per-page-change="changePerPage"
      @row-click="openEdit"
    >
      <template #cell-topic="{ row }">
        <div class="flex items-center gap-2.5">
          <RowActions :menu-id="row.id" :label="row.name" :items="rowActions(row)" />
          <span class="text-[12.5px] font-semibold text-ink">{{ row.name }}</span>
        </div>
      </template>
      <template #cell-status="{ row }">
        <span class="status-pill" :class="row.status === 'active' ? 'pill-ok' : 'pill-slate'">
          {{ row.status || 'active' }}
        </span>
      </template>
    </DataTable>

    <AppModal
      :open="modal === 'create' || modal === 'edit'"
      :title="modal === 'edit' ? 'Edit topic' : 'Create topic'"
      @close="closeModal"
    >
      <form id="topic-form" class="stack-form" @submit.prevent="save">
        <label>
          Name
          <input v-model="form.name" class="control" required placeholder="Topic name" />
        </label>
        <label>
          Bank
          <select v-select2 v-model="form.bank_id" class="control">
            <option value="">—</option>
            <option v-for="b in banks" :key="b.id" :value="b.id">{{ b.name }}</option>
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
        <button type="submit" form="topic-form" class="btn btn-primary" :disabled="saving">
          {{ saving ? 'Saving…' : modal === 'edit' ? 'Save changes' : 'Create' }}
        </button>
      </template>
    </AppModal>

    <AppModal
      :open="modal === 'delete'"
      title="Delete topic"
      size="sm"
      danger
      @close="closeModal"
    >
      <p class="modal-copy">
        Delete topic <b>{{ selected?.name }}</b>
        <template v-if="selected?.code"> ({{ selected.code }})</template>?
        Topics with questions cannot be deleted.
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
