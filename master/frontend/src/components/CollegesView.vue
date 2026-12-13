<script setup>
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import {
  ArrowLeft,
  Building2,
  CheckCircle2,
  Pencil,
  Plus,
  Power,
  RefreshCw,
  Server,
  ShieldOff,
} from 'lucide-vue-next'
import { api } from '../api'
import { getTenantId, setTenantId, clearTenantId } from '../tenant'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import PanelCard from './PanelCard.vue'
import RowActions from './RowActions.vue'

const colleges = ref([])
const loading = ref(true)
const detailLoading = ref(false)
const error = ref('')
const saving = ref(false)
const canManage = ref(false)
const activeTenantId = ref(getTenantId())

const screen = ref('list')
const detail = ref(null)
const homeCentre = ref(null)

const modal = ref(null)
const selected = ref(null)
const form = ref(emptyForm())
const filters = ref({ q: '', status: '' })
const page = ref(1)
const perPage = ref(15)
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })
const provisioned = ref(null)

function emptyForm() {
  return { code: '', name: '', city: '', country: 'NG', status: 'active' }
}

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return '0 colleges'
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

function serverSortRank(status) {
  const s = String(status || '').toLowerCase()
  if (s === 'active') return 0
  if (s === 'approved' || s === 'pending') return 1
  if (s === 'suspended') return 2
  if (s === 'revoked') return 4
  return 3
}

const servers = computed(() => {
  const list = [...(homeCentre.value?.servers || [])]
  list.sort((a, b) => {
    const rank = serverSortRank(a.status) - serverSortRank(b.status)
    if (rank !== 0) return rank
    return String(a.server_code || '').localeCompare(String(b.server_code || ''))
  })
  return list
})

const needsVenueProvision = computed(() => {
  if (!detail.value) return false
  if (!homeCentre.value) return true
  const usable = servers.value.some((s) => s.status && s.status !== 'revoked')
  return !usable
})

const statusSelects = [
  {
    key: 'status',
    label: 'Status',
    options: [
      { value: 'active', label: 'Active' },
      { value: 'inactive', label: 'Inactive' },
      { value: 'pending', label: 'Pending' },
    ],
  },
]

function statusTone(status) {
  if (status === 'active') return 'pill-ok'
  if (status === 'approved' || status === 'pending') return 'pill-warn'
  return 'pill-warn'
}

function collegeActions(college) {
  return [
    {
      key: 'open',
      label: 'Open details',
      icon: Building2,
      onSelect: () => openDetail(college),
    },
    {
      key: 'use-tenant',
      label: activeTenantId.value === college.id ? 'Active college' : 'Use college',
      icon: CheckCircle2,
      disabled: activeTenantId.value === college.id,
      onSelect: () => selectCollege(college.id),
    },
    {
      key: 'edit',
      label: 'Edit college',
      icon: Pencil,
      show: canManage.value,
      onSelect: () => openEdit(college),
    },
    {
      key: 'activate-application',
      label: 'Activate application',
      icon: CheckCircle2,
      show: canManage.value && college.status === 'pending',
      onSelect: () => activatePendingCollege(college),
    },
    {
      key: 'deactivate',
      label: 'Deactivate college',
      icon: Power,
      danger: true,
      show: canManage.value && college.status !== 'inactive',
      onSelect: () => openDeactivate(college),
    },
  ]
}

onMounted(async () => {
  try {
    const me = await api.me()
    canManage.value = !!me.data.is_platform_admin
    await load()
    await restoreFromLocation()
  } catch (e) {
    error.value = e.message
  }
  window.addEventListener('popstate', onLocationChange)
})

onBeforeUnmount(() => {
  window.removeEventListener('popstate', onLocationChange)
})

async function onLocationChange() {
  const root = window.location.pathname.replace(/^\/+|\/+$/g, '').split('/')[0]
  if (root !== 'colleges') return
  await restoreFromLocation()
}

function collegeRouteFromLocation() {
  const parts = window.location.pathname.replace(/^\/+|\/+$/g, '').split('/').filter(Boolean)
  if (parts[0] !== 'colleges') return { kind: 'list' }
  if (!parts[1]) return { kind: 'list' }
  return { kind: 'detail', id: parts[1] }
}

function syncCollegeLocation({ replace = false } = {}) {
  let next = '/colleges'
  if (screen.value === 'detail' && detail.value?.id) next = `/colleges/${detail.value.id}`
  if (window.location.pathname === next) return
  const url = `${next}${window.location.search}`
  if (replace) window.history.replaceState({ nav: 'Colleges' }, '', url)
  else window.history.pushState({ nav: 'Colleges' }, '', url)
}

async function restoreFromLocation() {
  const route = collegeRouteFromLocation()
  if (route.kind === 'list') {
    screen.value = 'list'
    detail.value = null
    homeCentre.value = null
    return
  }
  if (route.kind === 'detail') {
    await openDetail({ id: route.id }, { skipLocation: true })
  }
}

async function load(options = { resetPage: false }) {
  loading.value = true
  error.value = ''
  if (options.resetPage) page.value = 1
  try {
    const payload = await api.colleges({
      q: filters.value.q,
      status: filters.value.status,
      page: page.value,
      per_page: perPage.value,
    })
    colleges.value = payload.data || []
    meta.value = payload.meta || meta.value
    page.value = meta.value.current_page || page.value
  } catch (e) {
    error.value = e.message
  } finally {
    loading.value = false
  }
}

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
  form.value = emptyForm()
  modal.value = 'create'
}

function openEdit(college) {
  selected.value = college
  form.value = {
    code: college.code || '',
    name: college.name || '',
    city: college.city || '',
    country: college.country || 'NG',
    status: college.status || 'active',
  }
  modal.value = 'edit'
}

function openDeactivate(college) {
  selected.value = college
  modal.value = 'deactivate'
}

function closeModal({ force = false } = {}) {
  if (saving.value && !force) return
  modal.value = null
  selected.value = null
}

async function openDetail(college, options = {}) {
  const id = college?.id
  if (!id) return false
  detailLoading.value = true
  error.value = ''
  try {
    // Align tenant header so college-scoped centre calls succeed.
    setTenantId(id)
    activeTenantId.value = id
    const payload = await api.college(id)
    detail.value = payload.data
    homeCentre.value = payload.data?.home_centre || null
    screen.value = 'detail'
    if (!options.skipLocation) syncCollegeLocation()
    return true
  } catch (e) {
    error.value = e.message
    screen.value = 'list'
    detail.value = null
    homeCentre.value = null
    if (!options.skipLocation) syncCollegeLocation({ replace: true })
    return false
  } finally {
    detailLoading.value = false
  }
}

async function refreshDetail() {
  if (!detail.value?.id) return
  await openDetail(detail.value, { skipLocation: true })
}

function backToList() {
  screen.value = 'list'
  detail.value = null
  homeCentre.value = null
  syncCollegeLocation()
  load()
}

async function saveCollege() {
  saving.value = true
  error.value = ''
  try {
    if (modal.value === 'create') {
      const payload = await api.createCollege(form.value)
      const data = payload.data || {}
      const college = data.college || data
      closeModal({ force: true })
      if (data.server?.client_secret) {
        provisioned.value = {
          college,
          centre: data.centre,
          server: data.server,
          note: data.provisioning_note,
        }
        modal.value = 'credentials'
      } else if (college?.id) {
        await load()
        await openDetail(college)
      }
    } else if (modal.value === 'edit' && selected.value) {
      const editingId = selected.value.id
      await api.updateCollege(editingId, form.value)
      closeModal({ force: true })
      if (screen.value === 'detail' && detail.value?.id === editingId) {
        await refreshDetail()
      }
    }
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function closeCredentials() {
  const college = provisioned.value?.college
  provisioned.value = null
  modal.value = null
  await load()
  if (college?.id) await openDetail(college)
}

async function copyText(value) {
  if (!value) return
  try {
    await navigator.clipboard.writeText(String(value))
  } catch {
    error.value = 'Could not copy to clipboard.'
  }
}

async function confirmDeactivate() {
  if (!selected.value) return
  saving.value = true
  error.value = ''
  try {
    await api.updateCollege(selected.value.id, { status: 'inactive' })
    if (activeTenantId.value === selected.value.id) {
      clearTenantId()
      activeTenantId.value = ''
    }
    closeModal({ force: true })
    if (screen.value === 'detail') backToList()
    else await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function activatePendingCollege(college) {
  if (!college?.id) return
  saving.value = true
  error.value = ''
  try {
    await api.updateCollege(college.id, { status: 'active' })
    try {
      const payload = await api.provisionCollegeExamVenue(college.id)
      const data = payload.data || {}
      if (data.server?.client_secret) {
        provisioned.value = {
          college: data.college || college,
          centre: data.centre,
          server: data.server,
          note: data.provisioning_note,
        }
        modal.value = 'credentials'
      }
    } catch (provisionErr) {
      // College is active; venue may already exist from a prior attempt.
      error.value = `Activated, but venue provisioning needs attention: ${provisionErr.message}`
    }
    await load()
    if (screen.value === 'detail' && detail.value?.id === college.id) {
      await refreshDetail()
    }
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function selectCollege(id) {
  setTenantId(id)
  activeTenantId.value = id
}

async function runCentreAction(action) {
  if (!homeCentre.value?.id) return
  saving.value = true
  error.value = ''
  try {
    if (action === 'approve') await api.approveCentre(homeCentre.value.id)
    if (action === 'activate') await api.activateCentre(homeCentre.value.id)
    if (action === 'suspend') await api.suspendCentre(homeCentre.value.id, { notes: 'Suspended from college details' })
    await refreshDetail()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function provisionExamVenue() {
  if (!detail.value?.id || !canManage.value) return
  saving.value = true
  error.value = ''
  try {
    const payload = await api.provisionCollegeExamVenue(detail.value.id)
    const data = payload.data || {}
    if (data.server?.client_secret) {
      provisioned.value = {
        college: data.college || detail.value,
        centre: data.centre,
        server: data.server,
        note: data.provisioning_note,
      }
      modal.value = 'credentials'
    }
    await refreshDetail()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function activateServer(server) {
  if (!homeCentre.value?.id || !server?.id) return
  saving.value = true
  error.value = ''
  try {
    await api.activateCentreServer(homeCentre.value.id, server.id)
    await refreshDetail()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function revokeServer(server) {
  if (!homeCentre.value?.id || !server?.id) return
  saving.value = true
  error.value = ''
  try {
    await api.revokeCentreServer(homeCentre.value.id, server.id, { notes: 'Revoked from college details' })
    await refreshDetail()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

const columns = [
  {
    key: 'college',
    label: 'College',
    exportValue: (row) => `${row.code} · ${row.name}`,
    class: 'row-pin whitespace-nowrap',
    headerClass: 'row-pin',
  },
  {
    key: 'city',
    label: 'City',
    value: (row) => row.city || '—',
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12px] text-muted',
  },
  { key: 'status', label: 'Status', value: (row) => row.status },
]

const serverColumns = [
  {
    key: 'server',
    label: 'Server',
    exportValue: (row) => row.server_code || row.id,
    class: 'row-pin',
    headerClass: 'row-pin',
  },
  {
    key: 'hostname',
    label: 'Hostname',
    value: (row) => row.hostname || '—',
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12px] text-muted',
  },
  {
    key: 'client_id',
    label: 'Client ID',
    value: (row) => row.client_id || '—',
    headerClass: 'hidden lg:table-cell',
    class: 'hidden lg:table-cell font-mono text-[12px] text-muted',
  },
  {
    key: 'software_version',
    label: 'Version',
    value: (row) => (row.software_version ? `v${row.software_version}` : '—'),
    headerClass: 'hidden sm:table-cell',
    class: 'hidden sm:table-cell text-[12px] text-muted',
  },
  { key: 'status', label: 'Status', value: (row) => row.status },
]

const serverStatusSelects = [
  {
    key: 'status',
    label: 'Status',
    options: [
      { value: 'active', label: 'Active' },
      { value: 'pending', label: 'Pending' },
      { value: 'approved', label: 'Approved' },
      { value: 'suspended', label: 'Suspended' },
      { value: 'revoked', label: 'Revoked' },
    ],
  },
]

const serverFilters = ref({ q: '', status: '' })

const filteredServers = computed(() => {
  const status = serverFilters.value.status
  if (!status) return servers.value
  return servers.value.filter((row) => row.status === status)
})

const serverPageHint = computed(() => {
  const total = servers.value.length
  if (!total) return '0'
  const shown = filteredServers.value.length
  if (serverFilters.value.status && shown !== total) return `${shown} of ${total}`
  return `${total}`
})

function setServerFilter(key, value) {
  if (key === 'q') serverFilters.value.q = value
  else serverFilters.value[key] = value
}

function serverActions(server) {
  const items = []
  if (canManage.value && server.status !== 'active' && server.status !== 'revoked') {
    items.push({
      key: 'activate',
      label: 'Activate',
      icon: Power,
      onSelect: () => activateServer(server),
    })
  }
  if (canManage.value && server.status !== 'revoked') {
    items.push({
      key: 'revoke',
      label: 'Revoke',
      icon: ShieldOff,
      danger: true,
      onSelect: () => revokeServer(server),
    })
  }
  return items
}
</script>

<template>
  <div>
    <!-- LIST -->
    <template v-if="screen === 'list'">
      <PageHeader
        title="Colleges"
        description="Open a college to manage its profile, exam venue, and runtime servers."
        :icon="Building2"
      >
        <template #actions>
          <button v-if="canManage" type="button" class="btn btn-primary" @click="openCreate">
            <Plus :size="14" />
            Register college
          </button>
        </template>
      </PageHeader>

      <p v-if="error" class="module-error">{{ error }}</p>

      <DataTable
        title="Register"
        :hint="pageHint"
        filename="colleges"
        :columns="columns"
        :rows="colleges"
        :loading="loading"
        :q="filters.q"
        :filters="filters"
        :selects="statusSelects"
        search-placeholder="Search code, name or city"
        empty-title="No matching colleges"
        empty-description="Try a different search or status filter."
        search-mode="server"
        :server-meta="meta"
        @search="setFilter('q', $event)"
        @filter="setFilter"
        @page-change="goToPage"
        @per-page-change="changePerPage"
        @row-click="openDetail"
      >
        <template #cell-college="{ row: college }">
          <div class="flex items-center gap-2.5">
            <RowActions
              :menu-id="college.id"
              :label="college.name"
              :items="collegeActions(college)"
            />
            <button
              type="button"
              class="grid h-8 w-8 shrink-0 place-items-center rounded-tile border border-line bg-paper text-azure-600"
              @click="openDetail(college)"
            >
              <Building2 :size="16" />
            </button>
            <button type="button" class="min-w-0 text-left" @click="openDetail(college)">
              <span class="block font-mono text-[12.5px] font-semibold leading-tight text-ink">
                {{ college.code }}
                <small v-if="activeTenantId === college.id" class="tenant-chip">Active college</small>
              </span>
              <span class="mt-0.5 block text-[12px] leading-tight text-muted">
                {{ college.name }}
              </span>
            </button>
          </div>
        </template>
        <template #cell-status="{ row: college }">
          <span class="status-pill" :class="college.status === 'active' ? 'pill-ok' : 'pill-warn'">
            {{ college.status }}
          </span>
        </template>
      </DataTable>
    </template>

    <!-- DETAIL -->
    <template v-else-if="screen === 'detail' && detail">
      <PageHeader
        :title="`${detail.code} · ${detail.name}`"
        :description="detail.city ? `${detail.city}${detail.country ? `, ${detail.country}` : ''}` : 'College profile and exam venue'"
        :icon="Building2"
      >
        <template #actions>
          <button type="button" class="btn btn-secondary" @click="backToList">
            <ArrowLeft :size="14" /> Back
          </button>
          <button type="button" class="btn btn-secondary" :disabled="detailLoading" @click="refreshDetail">
            <RefreshCw :size="14" /> Refresh
          </button>
          <button
            type="button"
            class="btn btn-secondary"
            :disabled="activeTenantId === detail.id"
            @click="selectCollege(detail.id)"
          >
            <CheckCircle2 :size="14" />
            {{ activeTenantId === detail.id ? 'Active college' : 'Use college' }}
          </button>
          <button v-if="canManage" type="button" class="btn btn-secondary" @click="openEdit(detail)">
            <Pencil :size="14" /> Edit
          </button>
        </template>
      </PageHeader>

      <p v-if="error" class="module-error">{{ error }}</p>

      <div class="space-y-4">
        <PanelCard
          title="College & exam venue"
          :hint="homeCentre
            ? `${detail.status} · venue ${homeCentre.status} · ${servers.length} server${servers.length === 1 ? '' : 's'}`
            : `${detail.status} · venue not provisioned`"
          body-class="p-4 sm:p-5 space-y-4"
        >
          <dl class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3 text-[13px]">
            <div>
              <dt class="text-[11px] uppercase tracking-wide text-muted">College code</dt>
              <dd class="mt-0.5 font-mono font-semibold text-ink">{{ detail.code }}</dd>
            </div>
            <div>
              <dt class="text-[11px] uppercase tracking-wide text-muted">College name</dt>
              <dd class="mt-0.5 text-ink">{{ detail.name }}</dd>
            </div>
            <div>
              <dt class="text-[11px] uppercase tracking-wide text-muted">College status</dt>
              <dd class="mt-0.5">
                <span class="status-pill" :class="detail.status === 'active' ? 'pill-ok' : 'pill-warn'">
                  {{ detail.status }}
                </span>
              </dd>
            </div>
            <div>
              <dt class="text-[11px] uppercase tracking-wide text-muted">City</dt>
              <dd class="mt-0.5 text-ink">{{ detail.city || '—' }}</dd>
            </div>
            <div>
              <dt class="text-[11px] uppercase tracking-wide text-muted">Country</dt>
              <dd class="mt-0.5 text-ink">{{ detail.country || '—' }}</dd>
            </div>
            <div>
              <dt class="text-[11px] uppercase tracking-wide text-muted">Slug</dt>
              <dd class="mt-0.5 font-mono text-muted">{{ detail.slug || '—' }}</dd>
            </div>
            <template v-if="homeCentre">
              <div>
                <dt class="text-[11px] uppercase tracking-wide text-muted">Venue</dt>
                <dd class="mt-0.5">
                  <span class="font-mono font-semibold text-ink">{{ homeCentre.code }}</span>
                  <span class="text-muted"> · {{ homeCentre.name }}</span>
                </dd>
              </div>
              <div>
                <dt class="text-[11px] uppercase tracking-wide text-muted">Venue type</dt>
                <dd class="mt-0.5 capitalize text-ink">{{ String(homeCentre.type || '').replace('_', ' ') }}</dd>
              </div>
              <div>
                <dt class="text-[11px] uppercase tracking-wide text-muted">Venue status</dt>
                <dd class="mt-0.5">
                  <span class="status-pill" :class="statusTone(homeCentre.status)">{{ homeCentre.status }}</span>
                </dd>
              </div>
              <div>
                <dt class="text-[11px] uppercase tracking-wide text-muted">Capacity</dt>
                <dd class="mt-0.5 text-ink">{{ homeCentre.capacity ?? 0 }}</dd>
              </div>
              <div>
                <dt class="text-[11px] uppercase tracking-wide text-muted">Sync</dt>
                <dd class="mt-0.5 text-ink">{{ homeCentre.sync_status || '—' }}</dd>
              </div>
              <div>
                <dt class="text-[11px] uppercase tracking-wide text-muted">Venue location</dt>
                <dd class="mt-0.5 text-ink">
                  {{ [homeCentre.city, homeCentre.country].filter(Boolean).join(', ') || '—' }}
                </dd>
              </div>
            </template>
          </dl>

          <div v-if="homeCentre && canManage" class="flex flex-wrap gap-2">
            <button
              v-if="homeCentre.status === 'pending'"
              type="button"
              class="btn btn-secondary"
              :disabled="saving"
              @click="runCentreAction('approve')"
            >
              <CheckCircle2 :size="14" /> Approve
            </button>
            <button
              v-if="['approved', 'suspended'].includes(homeCentre.status)"
              type="button"
              class="btn btn-primary"
              :disabled="saving"
              @click="runCentreAction('activate')"
            >
              <Power :size="14" /> Activate
            </button>
            <button
              v-if="['active', 'approved'].includes(homeCentre.status)"
              type="button"
              class="btn btn-secondary"
              :disabled="saving"
              @click="runCentreAction('suspend')"
            >
              <ShieldOff :size="14" /> Suspend
            </button>
          </div>

          <div v-else-if="!homeCentre" class="space-y-3 border-t border-line pt-4">
            <p class="text-[13px] text-muted">
              No exam venue yet. Provisioning creates the venue and a primary runtime server (credentials shown once).
            </p>
            <button
              v-if="canManage"
              type="button"
              class="btn btn-primary"
              :disabled="saving"
              @click="provisionExamVenue"
            >
              <Plus :size="14" />
              {{ saving ? 'Provisioning…' : 'Provision exam venue' }}
            </button>
          </div>
        </PanelCard>

        <DataTable
          v-if="homeCentre"
          title="Runtime servers"
          :hint="serverPageHint"
          filename="runtime-servers"
          :columns="serverColumns"
          :rows="filteredServers"
          :q="serverFilters.q"
          :filters="serverFilters"
          :selects="serverStatusSelects"
          search-placeholder="Search server code, hostname, or client ID"
          empty-title="No runtime servers"
          empty-description="Provision a runtime credential pair for this exam venue."
          :paginate="true"
          :page-size="10"
          @search="setServerFilter('q', $event)"
          @filter="setServerFilter"
        >
          <template #actions>
            <button
              v-if="canManage && needsVenueProvision"
              type="button"
              class="btn btn-primary"
              :disabled="saving"
              @click="provisionExamVenue"
            >
              <Server :size="14" />
              {{ saving ? 'Provisioning…' : 'Provision runtime' }}
            </button>
          </template>
          <template #cell-server="{ row }">
            <div class="flex items-center gap-2.5">
              <RowActions
                v-if="serverActions(row).length"
                :menu-id="`server-${row.id}`"
                :label="row.server_code || row.id"
                :items="serverActions(row)"
              />
              <span class="min-w-0 font-mono text-[12.5px] font-semibold text-ink">
                {{ row.server_code || '—' }}
              </span>
            </div>
          </template>
          <template #cell-status="{ row }">
            <span class="status-pill" :class="statusTone(row.status)">{{ row.status }}</span>
          </template>
        </DataTable>
      </div>
    </template>

    <AppModal
      :open="modal === 'create' || modal === 'edit'"
      :title="modal === 'create' ? 'Register college' : 'Edit college'"
      @close="closeModal"
    >
      <form id="college-form" class="stack-form" @submit.prevent="saveCollege">
        <p v-if="modal === 'create'" class="modal-copy">
          Creating a college also provisions its exam venue and a Centre Runtime credential pair.
          The client secret is shown once.
        </p>
        <label>Code <input v-model="form.code" class="control" required maxlength="32" placeholder="e.g. FCT" /></label>
        <label>Name <input v-model="form.name" class="control" required placeholder="College name" /></label>
        <label>City <input v-model="form.city" class="control" placeholder="City" /></label>
        <label>Country <input v-model="form.country" class="control" placeholder="Country" /></label>
        <label v-if="modal === 'edit'">
          Status
          <select v-select2 v-model="form.status" class="control">
            <option value="active">active</option>
            <option value="inactive">inactive</option>
            <option value="pending">pending</option>
          </select>
        </label>
      </form>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="closeModal">
          Cancel
        </button>
        <button type="submit" form="college-form" class="btn btn-primary" :disabled="saving">
          {{ saving ? 'Saving…' : modal === 'create' ? 'Create & provision' : 'Save changes' }}
        </button>
      </template>
    </AppModal>

    <AppModal
      :open="modal === 'deactivate'"
      title="Deactivate college"
      size="sm"
      danger
      @close="closeModal"
    >
      <p class="modal-copy">
        Deactivate <b>{{ selected?.name }}</b>? Users will no longer treat it as an active college
        until it is reactivated.
      </p>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="closeModal">
          Cancel
        </button>
        <button type="button" class="btn btn-danger" :disabled="saving" @click="confirmDeactivate">
          {{ saving ? 'Working…' : 'Deactivate' }}
        </button>
      </template>
    </AppModal>

    <AppModal
      :open="modal === 'credentials'"
      title="Exam venue credentials"
      @close="closeCredentials"
    >
      <div class="stack-form">
        <p class="modal-copy">
          {{ provisioned?.note || 'Store these runtime credentials now. The client secret will not be shown again.' }}
        </p>
        <label>
          Venue
          <input
            class="control"
            readonly
            :value="provisioned?.centre ? `${provisioned.centre.code} · ${provisioned.centre.name}` : '—'"
          />
        </label>
        <label>
          Client ID
          <div class="flex gap-2">
            <input class="control font-mono" readonly :value="provisioned?.server?.client_id || ''" />
            <button type="button" class="btn btn-secondary" @click="copyText(provisioned?.server?.client_id)">
              Copy
            </button>
          </div>
        </label>
        <label>
          Client secret
          <div class="flex gap-2">
            <input class="control font-mono" readonly :value="provisioned?.server?.client_secret || ''" />
            <button type="button" class="btn btn-secondary" @click="copyText(provisioned?.server?.client_secret)">
              Copy
            </button>
          </div>
        </label>
      </div>
      <template #footer>
        <button type="button" class="btn btn-primary" @click="closeCredentials">
          I’ve saved the credentials
        </button>
      </template>
    </AppModal>
  </div>
</template>
