<script setup>
import { computed, onMounted, ref, watch } from 'vue'
import { Plus, RefreshCw, UserPlus, Users } from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import RowActions from './RowActions.vue'

const users = ref([])
const roles = ref([])
const academic = ref({ departments: [], courses: [] })
const loading = ref(true)
const error = ref('')
const saving = ref(false)
const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const page = ref(1)
const perPage = ref(15)
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })

const modal = ref(null)
const form = ref(emptyForm())
const filters = ref({ q: '', role: '' })

function emptyForm() {
  return {
    name: '',
    email: '',
    password: 'password',
    role_slug: 'lecturer',
    staff_number: '',
    scope: 'college',
    department_id: '',
    course_id: '',
  }
}

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return '0 users'
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

const roleSelects = computed(() => [
  {
    key: 'role',
    label: 'Role',
    options: roles.value.map((role) => ({ value: role.slug, label: role.name })),
  },
])

const coursesForDept = computed(() => {
  const deptId = form.value.department_id
  const list = academic.value.courses || []
  if (!deptId) return list
  return list.filter((c) => c.department_id === deptId)
})

function userActions(row) {
  return [
    {
      key: 'assign-again',
      label: 'Assign another role',
      icon: UserPlus,
      disabled: !collegeId.value,
      onSelect: () => openCreate(row),
    },
  ]
}

function assignmentLabel(r) {
  const role = r.role_name || r.role
  if (r.scope === 'course' && r.course) return `${role} · ${r.course.code}`
  if (r.scope === 'department' && r.department) return `${role} · ${r.department.code}`
  if (r.scope === 'course') return `${role} · course`
  if (r.scope === 'department') return `${role} · dept`
  return `${role} · college`
}

async function load(options = { resetPage: false }) {
  loading.value = true
  error.value = ''
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    users.value = []
    loading.value = false
    return
  }
  if (options.resetPage) page.value = 1
  try {
    const [userPayload, rolePayload, academicPayload] = await Promise.all([
      api.collegeUsers(collegeId.value, {
        q: filters.value.q,
        role: filters.value.role,
        page: page.value,
        per_page: perPage.value,
      }),
      api.roles(collegeId.value, { options: 1 }),
      api.academic(collegeId.value, { options: 1 }),
    ])
    users.value = userPayload.data || []
    meta.value = userPayload.meta || meta.value
    page.value = meta.value.current_page || page.value
    roles.value = rolePayload.data || []
    academic.value = {
      departments: academicPayload.data?.departments || [],
      courses: academicPayload.data?.courses || [],
    }
    if (roles.value.length && !roles.value.find((r) => r.slug === form.value.role_slug)) {
      form.value.role_slug = roles.value[0].slug
    }
  } catch (e) {
    error.value = e.message
  } finally {
    loading.value = false
  }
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

onMounted(load)

watch(
  () => form.value.scope,
  (scope) => {
    if (scope === 'college') {
      form.value.department_id = ''
      form.value.course_id = ''
    }
    if (scope === 'department') {
      form.value.course_id = ''
    }
  },
)

function setFilter(key, value) {
  if (key === 'q') filters.value.q = value
  else filters.value[key] = value
  load({ resetPage: true })
}

function openCreate(row = null) {
  form.value = emptyForm()
  if (row?.user) {
    form.value.name = row.user.name || ''
    form.value.email = row.user.email || ''
  }
  if (roles.value.length) form.value.role_slug = roles.value[0].slug
  if (academic.value.departments[0]) form.value.department_id = academic.value.departments[0].id
  if (academic.value.courses[0]) form.value.course_id = academic.value.courses[0].id
  modal.value = 'create'
}

function closeModal({ force = false } = {}) {
  if (saving.value && !force) return
  modal.value = null
}

const columns = [
  {
    key: 'user',
    label: 'User',
    exportValue: (row) => `${row.user?.name || ''} ${row.user?.email || ''}`.trim(),
    class: 'row-pin whitespace-nowrap',
    headerClass: 'row-pin',
  },
  {
    key: 'roles',
    label: 'Roles & scope',
    exportValue: (row) =>
      (row.roles || []).map((r) => assignmentLabel(r)).join('; '),
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell',
  },
  { key: 'status', label: 'Status', value: (row) => row.status },
]

async function createUser() {
  saving.value = true
  error.value = ''
  try {
    const body = {
      name: form.value.name,
      email: form.value.email,
      password: form.value.password,
      staff_number: form.value.staff_number || null,
      role_slug: form.value.role_slug,
      scope: form.value.scope,
      department_id:
        form.value.scope === 'department' || form.value.scope === 'course'
          ? form.value.department_id || null
          : null,
      course_id: form.value.scope === 'course' ? form.value.course_id || null : null,
    }
    await api.createCollegeUser(collegeId.value, body)
    closeModal({ force: true })
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <div>
    <PageHeader
      title="Users"
      description="Manage staff accounts and college access with scoped roles."
      :icon="Users"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load">
          <RefreshCw :size="14" />
          Refresh
        </button>
        <button
          type="button"
          class="btn btn-primary"
          :disabled="!collegeId"
          @click="openCreate()"
        >
          <Plus :size="14" />
          Add user
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <DataTable
      title="Access"
      :hint="pageHint"
      filename="college-users"
      :columns="columns"
      :rows="users"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      :selects="roleSelects"
      search-placeholder="Search name, email or role"
      empty-title="No matching users"
      empty-description="Try a different search or role filter."
      search-mode="server"
      :server-meta="meta"
      @search="setFilter('q', $event)"
      @filter="setFilter"
      @page-change="goToPage"
      @per-page-change="changePerPage"
    >
      <template #cell-user="{ row }">
        <div class="flex items-center gap-2.5">
          <RowActions
            :menu-id="String(row.id)"
            :label="row.user?.name || 'user'"
            :items="userActions(row)"
          />
          <span
            class="grid h-8 w-8 shrink-0 place-items-center rounded-full bg-navy-800 text-[11px] font-bold text-white"
          >
            {{ (row.user?.name || '?').slice(0, 2).toUpperCase() }}
          </span>
          <span class="min-w-0">
            <span class="block text-[12.5px] font-semibold leading-tight text-ink">
              {{ row.user?.name }}
            </span>
            <span class="mt-0.5 block text-[11.5px] leading-tight text-muted">
              {{ row.user?.email }}
            </span>
          </span>
        </div>
      </template>
      <template #cell-roles="{ row }">
        <span
          v-for="r in row.roles"
          :key="(r.id || r.role) + (r.department_id || '') + (r.course_id || '')"
          class="commercial-tag"
          :title="r.scope"
        >
          {{ assignmentLabel(r) }}
        </span>
      </template>
      <template #cell-status="{ row }">
        <span class="status-pill pill-ok">{{ row.status }}</span>
      </template>
    </DataTable>

    <AppModal :open="modal === 'create'" title="Add college user" @close="closeModal">
      <form id="user-form" class="stack-form" @submit.prevent="createUser">
        <label>Name <input v-model="form.name" class="control" required placeholder="Full name" /></label>
        <label>Email <input v-model="form.email" class="control" type="email" required placeholder="name@college.edu" /></label>
        <label>
          Password
          <input v-model="form.password" class="control" type="password" minlength="8" placeholder="At least 8 characters" />
        </label>
        <label>Staff number <input v-model="form.staff_number" class="control" placeholder="e.g. STF-001" /></label>
        <label>
          Role
          <select v-select2 v-model="form.role_slug" class="control">
            <option v-for="role in roles" :key="role.id" :value="role.slug">
              {{ role.name }}
            </option>
          </select>
        </label>
        <label>
          Scope
          <select v-select2 v-model="form.scope" class="control">
            <option value="college">College-wide</option>
            <option value="department">Department</option>
            <option value="course">Course</option>
          </select>
        </label>
        <label v-if="form.scope === 'department' || form.scope === 'course'">
          Department
          <select v-select2 v-model="form.department_id" class="control" required>
            <option disabled value="">Select department</option>
            <option v-for="d in academic.departments" :key="d.id" :value="d.id">
              {{ d.code }} · {{ d.name }}
            </option>
          </select>
        </label>
        <label v-if="form.scope === 'course'">
          Course
          <select v-select2 v-model="form.course_id" class="control" required>
            <option disabled value="">Select course</option>
            <option v-for="c in coursesForDept" :key="c.id" :value="c.id">
              {{ c.code }} · {{ c.name }}
            </option>
          </select>
        </label>
      </form>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="closeModal">
          Cancel
        </button>
        <button
          type="submit"
          form="user-form"
          class="btn btn-primary"
          :disabled="saving || !collegeId"
        >
          {{ saving ? 'Saving…' : 'Assign user' }}
        </button>
      </template>
    </AppModal>
  </div>
</template>
