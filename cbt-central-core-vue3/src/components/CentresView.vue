<script setup>
import { computed, onMounted, ref } from 'vue'
import {
  CheckCircle2, Plus, Power, RefreshCw, Server, ShieldOff, Building2,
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
const centres = ref([])
const filters = ref({ q: '', type: '', status: '' })
const page = ref(1)
const perPage = ref(15)
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })
const modal = ref(null)
const form = ref(emptyForm())
const detail = ref(null)
const serverForm = ref({ server_code: '', hostname: '', software_version: '0.1.0' })
const issuedSecret = ref(null)
const authCollegeId = ref('')
const colleges = ref([])

function emptyForm() {
  return {
    code: '',
    name: '',
    type: 'commercial',
    capacity: 200,
    city: '',
    country: 'NG',
    address: '',
  }
}

const filterSelects = computed(() => [
  {
    key: 'type',
    label: 'Type',
    options: [
      { value: 'college_owned', label: 'College-owned' },
      { value: 'commercial', label: 'Commercial' },
    ],
  },
  {
    key: 'status',
    label: 'Status',
    options: [
      { value: 'pending', label: 'Pending' },
      { value: 'approved', label: 'Approved' },
      { value: 'active', label: 'Active' },
      { value: 'suspended', label: 'Suspended' },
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
    { key: 'open', label: 'Manage', icon: Building2, onSelect: () => openDetail(row) },
  ]
}

async function load(options = { resetPage: false }) {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  if (options.resetPage) page.value = 1
  try {
    const [centrePayload, collegePayload] = await Promise.all([
      api.centres({
        ...filters.value,
        page: page.value,
        per_page: perPage.value,
      }),
      api.colleges({ options: 1 }),
    ])
    centres.value = centrePayload.data || []
    meta.value = centrePayload.meta || meta.value
    page.value = meta.value.current_page || page.value
    colleges.value = collegePayload.data || []
    authCollegeId.value = collegeId.value || colleges.value[0]?.id || ''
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
  form.value = {
    ...emptyForm(),
  }
  modal.value = 'create'
}

async function openDetail(row) {
  error.value = ''
  issuedSecret.value = null
  try {
    const payload = await api.centre(row.id)
    detail.value = payload.data
    serverForm.value = { server_code: '', hostname: '', software_version: '0.1.0' }
    modal.value = 'detail'
  } catch (e) {
    error.value = e.message
  }
}

async function saveCreate() {
  saving.value = true
  error.value = ''
  try {
    const body = {
      ...form.value,
      owner_college_id: form.value.type === 'college_owned' ? (collegeId.value || null) : null,
      capacity: Number(form.value.capacity) || 0,
    }
    const payload = await api.createCentre(body)
    modal.value = null
    await load()
    await openDetail(payload.data)
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function approve() {
  saving.value = true
  try {
    const payload = await api.approveCentre(detail.value.id)
    detail.value = payload.data
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function activate() {
  saving.value = true
  try {
    const payload = await api.activateCentre(detail.value.id)
    detail.value = payload.data
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function suspend() {
  saving.value = true
  try {
    const payload = await api.suspendCentre(detail.value.id, { notes: 'Suspended from admin UI' })
    detail.value = payload.data
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function authorizeCollege() {
  if (!authCollegeId.value) return
  saving.value = true
  try {
    const payload = await api.authorizeCentreCollege(detail.value.id, {
      college_id: authCollegeId.value,
    })
    detail.value = payload.data
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function registerServer() {
  saving.value = true
  error.value = ''
  issuedSecret.value = null
  try {
    const payload = await api.registerCentreServer(detail.value.id, serverForm.value)
    issuedSecret.value = payload.data
    const refreshed = await api.centre(detail.value.id)
    detail.value = refreshed.data
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function activateServer(server) {
  saving.value = true
  try {
    await api.activateCentreServer(detail.value.id, server.id)
    const refreshed = await api.centre(detail.value.id)
    detail.value = refreshed.data
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function revokeServer(server) {
  saving.value = true
  try {
    await api.revokeCentreServer(detail.value.id, server.id, { notes: 'Revoked from UI' })
    const refreshed = await api.centre(detail.value.id)
    detail.value = refreshed.data
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function statusTone(status) {
  if (status === 'active') return 'pill-ok'
  if (status === 'approved') return 'pill-azure'
  if (status === 'pending') return 'pill-warn'
  if (status === 'suspended' || status === 'revoked') return 'pill-slate'
  return 'pill-warn'
}

const columns = [
  {
    key: 'centre',
    label: 'Centre',
    exportValue: (row) => `${row.code} · ${row.name}`,
    class: 'row-pin',
    headerClass: 'row-pin',
  },
  {
    key: 'type',
    label: 'Type',
    value: (row) => String(row.type || '').replace('_', ' '),
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12px] capitalize text-muted',
  },
  { key: 'capacity', label: 'Capacity', class: 'text-[12px] text-muted' },
  { key: 'status', label: 'Status', value: (row) => row.status },
]
</script>

<template>
  <div>
    <PageHeader
      title="Examination Centres"
      description="College exam venues are provisioned when a college is registered. Use this page for commercial centres or rare overrides."
      :icon="Building2"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load">
          <RefreshCw :size="14" /> Refresh
        </button>
        <button type="button" class="btn btn-primary" @click="openCreate">
          <Plus :size="14" /> Register centre
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <DataTable
      title="Centres"
      :hint="pageHint"
      filename="centres"
      :columns="columns"
      :rows="centres"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      :selects="filterSelects"
      search-placeholder="Search code or name"
      empty-title="No centres yet"
      empty-description="Nothing to show yet."
      :server-meta="meta"
      @search="setFilter('q', $event)"
      @filter="setFilter"
      @page-change="goToPage"
      @per-page-change="changePerPage"
      @row-click="openDetail"
    >
      <template #cell-centre="{ row }">
        <div class="flex items-start gap-2.5">
          <RowActions :menu-id="row.id" :label="row.code" :items="actions(row)" />
          <span class="min-w-0">
            <span class="block font-mono text-[12.5px] font-semibold text-ink">{{ row.code }}</span>
            <span class="mt-0.5 block text-[12px] text-muted">{{ row.name }}</span>
          </span>
        </div>
      </template>
      <template #cell-status="{ row }">
        <span class="status-pill" :class="statusTone(row.status)">{{ row.status }}</span>
      </template>
    </DataTable>

    <AppModal :open="modal === 'create'" title="Register centre" @close="modal = null">
      <form id="centre-form" class="stack-form" @submit.prevent="saveCreate">
        <label>Code <input v-model="form.code" class="control" required maxlength="64" placeholder="e.g. MAIN-CBT" /></label>
        <label>Name <input v-model="form.name" class="control" required placeholder="Centre name" /></label>
        <label>
          Type
          <select v-select2 v-model="form.type" class="control">
            <option value="commercial">Commercial</option>
            <option value="college_owned">College-owned (home override)</option>
          </select>
        </label>
        <p v-if="form.type === 'college_owned'" class="text-[12px] text-muted">
          Prefer registering the college instead — that auto-provisions the exam venue. A second college-owned venue is rejected.
        </p>
        <label>Capacity <input v-model.number="form.capacity" type="number" min="0" class="control" placeholder="e.g. 500" /></label>
        <label>City <input v-model="form.city" class="control" placeholder="City" /></label>
        <label>Address <input v-model="form.address" class="control" placeholder="Street address" /></label>
      </form>
      <template #footer>
        <button type="button" class="btn btn-secondary" @click="modal = null">Cancel</button>
        <button type="submit" form="centre-form" class="btn btn-primary" :disabled="saving">
          {{ saving ? 'Saving…' : 'Register' }}
        </button>
      </template>
    </AppModal>

    <AppModal :open="modal === 'detail'" :title="detail ? `${detail.code} · ${detail.name}` : 'Centre'" size="lg" @close="modal = null; load()">
      <div v-if="detail" class="space-y-4">
        <div class="flex flex-wrap gap-2">
          <span class="status-pill" :class="statusTone(detail.status)">{{ detail.status }}</span>
          <span class="text-[12px] text-muted">{{ detail.capacity }} seats · {{ detail.sync_status }}</span>
        </div>

        <div class="flex flex-wrap gap-2">
          <button v-if="detail.status === 'pending'" type="button" class="btn btn-secondary" :disabled="saving" @click="approve">
            <CheckCircle2 :size="14" /> Approve
          </button>
          <button v-if="['approved', 'suspended'].includes(detail.status)" type="button" class="btn btn-primary" :disabled="saving" @click="activate">
            <Power :size="14" /> Activate
          </button>
          <button v-if="['active', 'approved'].includes(detail.status)" type="button" class="btn btn-secondary" :disabled="saving" @click="suspend">
            <ShieldOff :size="14" /> Suspend
          </button>
        </div>

        <div v-if="detail.type === 'commercial'" class="space-y-2 rounded-panel border border-line p-3">
          <p class="text-[12px] font-semibold text-ink">Authorize college</p>
          <div class="flex gap-2">
            <select v-select2 v-model="authCollegeId" class="control">
              <option v-for="c in colleges" :key="c.id" :value="c.id">{{ c.code }} · {{ c.name }}</option>
            </select>
            <button type="button" class="btn btn-secondary" :disabled="saving" @click="authorizeCollege">Authorize</button>
          </div>
          <ul class="space-y-1">
            <li v-for="a in detail.authorizations || []" :key="a.id" class="text-[12px] text-muted">
              {{ a.college?.code }} · {{ a.status }}
            </li>
          </ul>
        </div>

        <div class="space-y-2 rounded-panel border border-line p-3">
          <p class="text-[12px] font-semibold text-ink">Register Centre Runtime server</p>
          <div class="grid gap-2 sm:grid-cols-3">
            <input v-model="serverForm.server_code" class="control" placeholder="Server code" />
            <input v-model="serverForm.hostname" class="control" placeholder="Hostname" />
            <input v-model="serverForm.software_version" class="control" placeholder="Version" />
          </div>
          <button type="button" class="btn btn-secondary" :disabled="saving || !serverForm.server_code" @click="registerServer">
            <Server :size="14" /> Register server
          </button>
          <p v-if="issuedSecret" class="rounded-panel border border-line bg-canvas/60 px-3 py-2 font-mono text-[11px] text-ink">
            client_id: {{ issuedSecret.client_id }}<br />
            client_secret: {{ issuedSecret.client_secret }}
            <span class="mt-1 block text-muted">{{ issuedSecret.secret_note }}</span>
          </p>
        </div>

        <div>
          <p class="mb-2 text-[12px] font-semibold text-ink">Servers</p>
          <ul class="space-y-1">
            <li
              v-for="s in detail.servers || []"
              :key="s.id"
              class="flex items-center justify-between gap-2 rounded-panel border border-line px-3 py-2 text-[12px]"
            >
              <span>
                <b class="font-mono text-ink">{{ s.server_code }}</b>
                · {{ s.status }}
                <small class="mt-0.5 block text-muted">{{ s.client_id }}</small>
              </span>
              <span class="flex gap-1">
                <button
                  v-if="s.status === 'pending'"
                  type="button"
                  class="btn btn-sm btn-secondary"
                  @click="activateServer(s)"
                >
                  Activate
                </button>
                <button
                  v-if="s.status !== 'revoked'"
                  type="button"
                  class="btn btn-sm btn-secondary"
                  @click="revokeServer(s)"
                >
                  Revoke
                </button>
              </span>
            </li>
          </ul>
        </div>
      </div>
      <template #footer>
        <button type="button" class="btn btn-secondary" @click="modal = null; load()">Close</button>
      </template>
    </AppModal>
  </div>
</template>
