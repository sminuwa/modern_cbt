<script setup>
import { computed, onMounted, ref, watch } from 'vue'
import { KeyRound, Plus, RefreshCw, Shield } from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import PanelCard from './PanelCard.vue'

const PAGES = {
  roles: {
    title: 'Roles',
    description: 'System and college roles with their granted permissions.',
  },
  permissions: {
    title: 'Permissions',
    description: 'Catalogue of actions that can be granted to roles.',
  },
  scope: {
    title: 'Scope',
    description: 'Role assignments bounded to college, department, or course.',
  },
}

const props = defineProps({
  page: {
    type: String,
    required: true,
    validator: (v) => ['roles', 'permissions', 'scope'].includes(v),
  },
})

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const error = ref('')
const saving = ref(false)

const roles = ref([])
const permissions = ref([])
const assignments = ref([])
const academic = ref({ departments: [], courses: [] })

const filters = ref({ q: '', scope: '' })
const pageNum = ref(1)
const perPage = ref(15)
const listMeta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })

const selectedRoleId = ref('')
const selectedRoleSnapshot = ref(null)
const modal = ref(null)
const form = ref(emptyRoleForm())
const assignForm = ref(emptyAssignForm())

const meta = computed(() => PAGES[props.page] || PAGES.roles)

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!listMeta.value.total) return '0'
  return `${listMeta.value.from}–${listMeta.value.to} of ${listMeta.value.total}`
})

function emptyRoleForm() {
  return { name: '', slug: '', permissions: [] }
}

function emptyAssignForm() {
  return {
    name: '',
    email: '',
    password: 'password',
    staff_number: '',
    role_slug: 'lecturer',
    scope: 'college',
    department_id: '',
    course_id: '',
  }
}

const selectedRole = computed(
  () =>
    (selectedRoleSnapshot.value?.id === selectedRoleId.value && selectedRoleSnapshot.value) ||
    roles.value.find((r) => r.id === selectedRoleId.value) ||
    selectedRoleSnapshot.value ||
    null,
)

const permissionGroups = computed(() => {
  const groups = {}
  for (const p of permissions.value) {
    const key = p.group || 'general'
    if (!groups[key]) groups[key] = []
    groups[key].push(p)
  }
  return Object.entries(groups).map(([group, items]) => ({ group, items }))
})

const coursesForDept = computed(() => {
  const deptId = assignForm.value.department_id
  const list = academic.value.courses || []
  if (!deptId) return list
  return list.filter((c) => c.department_id === deptId)
})

const scopeSelects = computed(() => [
  {
    key: 'scope',
    label: 'Scope',
    options: [
      { value: 'college', label: 'College' },
      { value: 'department', label: 'Department' },
      { value: 'course', label: 'Course' },
    ],
  },
])

function scopeLabel(row) {
  if (row.scope === 'course' && row.course) return `Course · ${row.course.code}`
  if (row.scope === 'department' && row.department) return `Department · ${row.department.code}`
  if (row.scope === 'course') return 'Course'
  if (row.scope === 'department') return 'Department'
  return 'College-wide'
}

function selectRole(role) {
  selectedRoleId.value = role.id
  selectedRoleSnapshot.value = role
}

async function load(options = { resetPage: false }) {
  loading.value = true
  error.value = ''
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    roles.value = []
    assignments.value = []
    permissions.value = []
    loading.value = false
    return
  }
  if (options.resetPage) pageNum.value = 1
  try {
    if (props.page === 'permissions') {
      const permPayload = await api.permissions({
        q: filters.value.q,
        page: pageNum.value,
        per_page: perPage.value,
      })
      permissions.value = permPayload.data || []
      listMeta.value = permPayload.meta || listMeta.value
    } else if (props.page === 'roles') {
      const [rolePayload, permPayload] = await Promise.all([
        api.roles(collegeId.value, {
          q: filters.value.q,
          page: pageNum.value,
          per_page: perPage.value,
        }),
        api.permissions({ options: 1 }),
      ])
      roles.value = rolePayload.data || []
      listMeta.value = rolePayload.meta || listMeta.value
      permissions.value = permPayload.data || []
      const found = roles.value.find((r) => r.id === selectedRoleId.value)
      if (found) {
        selectedRoleSnapshot.value = found
      } else if (!selectedRoleId.value && roles.value[0]) {
        selectedRoleId.value = roles.value[0].id
        selectedRoleSnapshot.value = roles.value[0]
      } else if (selectedRoleId.value && !found && !selectedRoleSnapshot.value) {
        selectedRoleId.value = roles.value[0]?.id || ''
        selectedRoleSnapshot.value = roles.value[0] || null
      }
    } else {
      const [assignPayload, rolePayload, academicPayload] = await Promise.all([
        api.roleAssignments(collegeId.value, {
          q: filters.value.q,
          scope: filters.value.scope,
          page: pageNum.value,
          per_page: perPage.value,
        }),
        api.roles(collegeId.value, { options: 1 }),
        api.academic(collegeId.value, { options: 1 }),
      ])
      assignments.value = assignPayload.data || []
      listMeta.value = assignPayload.meta || listMeta.value
      roles.value = rolePayload.data || []
      academic.value = {
        departments: academicPayload.data?.departments || [],
        courses: academicPayload.data?.courses || [],
      }
      if (roles.value.length && !roles.value.find((r) => r.slug === assignForm.value.role_slug)) {
        assignForm.value.role_slug = roles.value[0].slug
      }
    }
    pageNum.value = listMeta.value.current_page || pageNum.value
  } catch (e) {
    error.value = e.message
  } finally {
    loading.value = false
  }
}

onMounted(load)
watch(
  () => props.page,
  () => {
    filters.value = { q: '', scope: '' }
    modal.value = null
    pageNum.value = 1
    selectedRoleId.value = ''
    selectedRoleSnapshot.value = null
    load()
  },
)

watch(
  () => assignForm.value.scope,
  (scope) => {
    if (scope === 'college') {
      assignForm.value.department_id = ''
      assignForm.value.course_id = ''
    }
    if (scope === 'department') {
      assignForm.value.course_id = ''
    }
  },
)

function setFilter(key, value) {
  if (key === 'q') filters.value.q = value
  else filters.value[key] = value
  load({ resetPage: true })
}

function goToPage(next) {
  const target = Number(next)
  if (!Number.isFinite(target) || target < 1 || target > listMeta.value.last_page || target === pageNum.value) return
  pageNum.value = target
  load()
}

function changePerPage(size) {
  perPage.value = Number(size) || perPage.value
  pageNum.value = 1
  load()
}

function openCreateRole() {
  form.value = emptyRoleForm()
  modal.value = 'role'
}

function openAssign() {
  assignForm.value = emptyAssignForm()
  if (roles.value.length) assignForm.value.role_slug = roles.value[0].slug
  if (academic.value.departments[0]) assignForm.value.department_id = academic.value.departments[0].id
  if (academic.value.courses[0]) assignForm.value.course_id = academic.value.courses[0].id
  modal.value = 'assign'
}

function openEditRole(role) {
  if (!role || role.is_system || role.college_id == null) {
    error.value = 'System roles are fixed. Create a college role to customise permissions.'
    return
  }
  form.value = {
    name: role.name,
    slug: role.slug,
    permissions: (role.permissions || [])
      .map((p) => (typeof p === 'string' ? p : p?.slug))
      .filter(Boolean),
  }
  selectedRoleId.value = role.id
  selectedRoleSnapshot.value = role
  modal.value = 'edit-role'
}

function togglePermission(slug) {
  const set = new Set(form.value.permissions)
  if (set.has(slug)) set.delete(slug)
  else set.add(slug)
  form.value.permissions = [...set]
}

async function saveRole() {
  saving.value = true
  error.value = ''
  try {
    if (modal.value === 'edit-role') {
      await api.updateRole(collegeId.value, selectedRoleId.value, {
        name: form.value.name,
        permissions: form.value.permissions,
      })
    } else {
      const payload = await api.createRole(collegeId.value, {
        name: form.value.name,
        slug: form.value.slug || undefined,
        permissions: form.value.permissions,
      })
      selectedRoleId.value = payload.data?.id || selectedRoleId.value
      selectedRoleSnapshot.value = payload.data || selectedRoleSnapshot.value
    }
    modal.value = null
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function saveAssign() {
  saving.value = true
  error.value = ''
  try {
    const body = {
      name: assignForm.value.name,
      email: assignForm.value.email,
      password: assignForm.value.password,
      staff_number: assignForm.value.staff_number || null,
      role_slug: assignForm.value.role_slug,
      scope: assignForm.value.scope,
      department_id:
        assignForm.value.scope === 'department' || assignForm.value.scope === 'course'
          ? assignForm.value.department_id || null
          : null,
      course_id: assignForm.value.scope === 'course' ? assignForm.value.course_id || null : null,
    }
    await api.createCollegeUser(collegeId.value, body)
    modal.value = null
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

const roleColumns = [
  { key: 'name', label: 'Name' },
  { key: 'slug', label: 'Slug', class: 'font-mono text-[11.5px] text-muted' },
  {
    key: 'type',
    label: 'Type',
    value: (row) => (row.is_system ? 'system' : 'custom'),
  },
  {
    key: 'permissions',
    label: 'Permissions',
    value: (row) => `${(row.permissions || []).length}`,
    exportValue: (row) =>
      (row.permissions || [])
        .map((p) => (typeof p === 'string' ? p : p?.slug || p?.name || ''))
        .filter(Boolean)
        .join(', '),
    exportLabel: 'Permissions',
  },
]

const permissionColumns = [
  { key: 'group', label: 'Group' },
  { key: 'name', label: 'Name' },
  { key: 'slug', label: 'Slug', class: 'font-mono text-[11.5px] text-muted' },
]

const scopeColumns = [
  {
    key: 'user',
    label: 'User',
    exportValue: (row) => `${row.user?.name || ''} ${row.user?.email || ''}`.trim(),
  },
  {
    key: 'role',
    label: 'Role',
    value: (row) => row.role_name || row.role,
  },
  { key: 'scope', label: 'Scope', value: (row) => row.scope },
  {
    key: 'boundary',
    label: 'Boundary',
    value: (row) => scopeLabel(row),
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12.5px] text-muted',
  },
]
</script>

<template>
  <div>
    <PageHeader :title="meta.title" :description="meta.description" :icon="Shield">
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load">
          <RefreshCw :size="14" /> Refresh
        </button>
        <button
          v-if="page === 'scope'"
          type="button"
          class="btn btn-primary"
          :disabled="!collegeId"
          @click="openAssign"
        >
          <KeyRound :size="14" /> Assign with scope
        </button>
        <button
          v-if="page === 'roles'"
          type="button"
          class="btn btn-primary"
          :disabled="!collegeId"
          @click="openCreateRole"
        >
          <Plus :size="14" /> Custom role
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <div v-if="page === 'roles'" class="grid gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)]">
      <DataTable
        title="Roles"
        :hint="pageHint"
        filename="roles"
        :columns="roleColumns"
        :rows="roles"
        :loading="loading"
        :q="filters.q"
        :filters="filters"
        search-placeholder="Search roles"
        empty-title="No roles"
        empty-description="Nothing to show yet."
        search-mode="server"
        :server-meta="listMeta"
        @search="setFilter('q', $event)"
        @page-change="goToPage"
        @per-page-change="changePerPage"
        @row-click="selectRole"
      >
        <template #cell-name="{ row: role }">
          <button
            type="button"
            class="w-full cursor-pointer text-left"
            :class="selectedRole?.id === role.id ? 'font-semibold text-azure-700' : ''"
            @click="selectRole(role)"
          >
            {{ role.name }}
          </button>
        </template>
        <template #cell-slug="{ row: role }">
          <button type="button" class="w-full cursor-pointer text-left font-mono" @click="selectRole(role)">
            {{ role.slug }}
          </button>
        </template>
        <template #cell-type="{ row: role }">
          <span class="status-pill" :class="role.is_system ? 'pill-slate' : 'pill-ok'">
            {{ role.is_system ? 'system' : 'custom' }}
          </span>
        </template>
        <template #cell-permissions="{ row: role }">
          <span class="text-[12px] text-muted">
            {{ (role.permissions || []).length }}
            <span v-if="role.permissions?.length" class="text-faint"> · {{ role.permissions.slice(0, 3).join(', ') }}<template v-if="role.permissions.length > 3">…</template></span>
          </span>
        </template>
      </DataTable>

      <PanelCard
        :title="selectedRole ? selectedRole.name : 'Role detail'"
        :hint="selectedRole ? selectedRole.slug : 'Select a role'"
      >
        <div v-if="!selectedRole" class="px-5 py-10 text-center text-[13px] text-muted">
          Select a role to inspect its permissions.
        </div>
        <template v-else>
          <div class="flex flex-wrap items-center gap-2 border-b border-line px-4 py-3">
            <span class="status-pill" :class="selectedRole.is_system ? 'pill-slate' : 'pill-ok'">
              {{ selectedRole.is_system ? 'system' : 'college custom' }}
            </span>
            <button
              v-if="!selectedRole.is_system && selectedRole.college_id"
              type="button"
              class="btn btn-secondary ml-auto"
              @click="openEditRole(selectedRole)"
            >
              Edit permissions
            </button>
          </div>
          <div class="px-4 py-3">
            <p class="micro-sm mb-2 text-faint">Granted permissions</p>
            <div class="flex flex-wrap gap-1.5">
              <span
                v-for="slug in selectedRole.permissions || []"
                :key="slug"
                class="commercial-tag"
              >
                {{ slug }}
              </span>
              <span
                v-if="!(selectedRole.permissions || []).length"
                class="text-[13px] text-muted"
              >
                No permissions attached.
              </span>
            </div>
          </div>
        </template>
      </PanelCard>
    </div>

    <DataTable
      v-else-if="page === 'permissions'"
      title="Permission catalogue"
      :hint="pageHint"
      filename="permissions"
      :columns="permissionColumns"
      :rows="permissions"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      search-placeholder="Search permissions"
      empty-title="No permissions"
      empty-description="Nothing to show yet."
      search-mode="server"
      :server-meta="listMeta"
      @search="setFilter('q', $event)"
      @page-change="goToPage"
      @per-page-change="changePerPage"
    />

    <DataTable
      v-else
      title="Scoped assignments"
      :hint="pageHint"
      filename="scoped-assignments"
      :columns="scopeColumns"
      :rows="assignments"
      :loading="loading"
      :row-key="(row) => row.id || row.key"
      :q="filters.q"
      :filters="filters"
      :selects="scopeSelects"
      search-placeholder="Search user, role or scope"
      empty-title="No scoped assignments yet"
      empty-description="Assign a role with college, department, or course scope."
      search-mode="server"
      :server-meta="listMeta"
      @search="setFilter('q', $event)"
      @filter="setFilter"
      @page-change="goToPage"
      @per-page-change="changePerPage"
    >
      <template #cell-user="{ row }">
        <span class="block text-[13px] font-semibold text-ink">{{ row.user?.name }}</span>
        <span class="text-[11.5px] text-muted">{{ row.user?.email }}</span>
      </template>
      <template #cell-scope="{ row }">
        <span class="status-pill pill-slate">{{ row.scope }}</span>
      </template>
    </DataTable>

    <AppModal
      :open="modal === 'role' || modal === 'edit-role'"
      :title="modal === 'edit-role' ? 'Edit college role' : 'Create college role'"
      @close="modal = null"
    >
      <form id="role-form" class="stack-form" @submit.prevent="saveRole">
        <label>
          Name
          <input v-model="form.name" class="control" required placeholder="Role name" />
        </label>
        <label v-if="modal === 'role'">
          Slug <span class="text-faint">(optional)</span>
          <input v-model="form.slug" class="control" placeholder="auto from name" />
        </label>
        <div>
          <p class="mb-2 text-[13px] font-medium text-ink">Permissions</p>
          <div class="max-h-64 space-y-3 overflow-y-auto rounded-panel border border-line p-3">
            <section v-for="group in permissionGroups" :key="group.group">
              <p class="micro-sm mb-1.5 uppercase text-faint">{{ group.group }}</p>
              <label
                v-for="perm in group.items"
                :key="perm.id"
                class="choice mb-1 w-full"
              >
                <input
                  type="checkbox"
                  :checked="form.permissions.includes(perm.slug)"
                  @change="togglePermission(perm.slug)"
                />
                <span>
                  <span class="font-medium">{{ perm.name }}</span>
                  <span class="mt-0.5 block font-mono text-[11px] text-muted">{{ perm.slug }}</span>
                </span>
              </label>
            </section>
          </div>
        </div>
      </form>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="modal = null">
          Cancel
        </button>
        <button
          type="submit"
          form="role-form"
          class="btn btn-primary"
          :disabled="saving || !form.permissions.length"
        >
          {{ saving ? 'Saving…' : modal === 'edit-role' ? 'Update role' : 'Create role' }}
        </button>
      </template>
    </AppModal>

    <AppModal :open="modal === 'assign'" title="Assign role with scope" @close="modal = null">
      <form id="assign-form" class="stack-form" @submit.prevent="saveAssign">
        <label>Name <input v-model="assignForm.name" class="control" required placeholder="Full name" /></label>
        <label>Email <input v-model="assignForm.email" type="email" class="control" required placeholder="name@college.edu" /></label>
        <label>
          Password
          <input v-model="assignForm.password" type="password" class="control" minlength="8" placeholder="At least 8 characters" />
        </label>
        <label>Staff number <input v-model="assignForm.staff_number" class="control" placeholder="e.g. STF-001" /></label>
        <label>
          Role
          <select v-select2 v-model="assignForm.role_slug" class="control">
            <option v-for="role in roles" :key="role.id" :value="role.slug">
              {{ role.name }}
            </option>
          </select>
        </label>
        <label>
          Scope
          <select v-select2 v-model="assignForm.scope" class="control">
            <option value="college">College-wide</option>
            <option value="department">Department</option>
            <option value="course">Course</option>
          </select>
        </label>
        <label v-if="assignForm.scope === 'department' || assignForm.scope === 'course'">
          Department
          <select v-select2 v-model="assignForm.department_id" class="control" required>
            <option disabled value="">Select department</option>
            <option v-for="d in academic.departments" :key="d.id" :value="d.id">
              {{ d.code }} · {{ d.name }}
            </option>
          </select>
        </label>
        <label v-if="assignForm.scope === 'course'">
          Course
          <select v-select2 v-model="assignForm.course_id" class="control" required>
            <option disabled value="">Select course</option>
            <option v-for="c in coursesForDept" :key="c.id" :value="c.id">
              {{ c.code }} · {{ c.name }}
            </option>
          </select>
        </label>
        <p class="text-[12px] text-muted">
          College-wide applies everywhere. Department limits to that unit. Course limits to a single course unit.
        </p>
      </form>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="modal = null">
          Cancel
        </button>
        <button type="submit" form="assign-form" class="btn btn-primary" :disabled="saving">
          {{ saving ? 'Saving…' : 'Assign' }}
        </button>
      </template>
    </AppModal>
  </div>
</template>