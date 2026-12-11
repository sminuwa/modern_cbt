<script setup>
import { computed, onMounted, ref } from 'vue'
import {
  Plus, Power, RefreshCw, Server, ShieldOff,
} from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import RowActions from './RowActions.vue'

const loading = ref(true)
const error = ref('')
const saving = ref(false)
const servers = ref([])
const centres = ref([])
const filters = ref({ q: '', status: '', centre_id: '' })
const page = ref(1)
const perPage = ref(15)
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })
const modal = ref(null)
const form = ref(emptyForm())
const issuedSecret = ref(null)

function emptyForm() {
  return {
    centre_id: '',
    server_code: '',
    hostname: '',
    software_version: '0.1.0',
  }
}

const filterSelects = computed(() => [
  {
    key: 'status',
    label: 'Status',
    options: [
      { value: 'pending', label: 'Pending' },
      { value: 'active', label: 'Active' },
      { value: 'revoked', label: 'Revoked' },
    ],
  },
  {
    key: 'centre_id',
    label: 'Centre',
    options: centres.value.map((c) => ({
      value: c.id,
      label: `${c.code} · ${c.name}`,
    })),
  },
])

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return '0'
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

const columns = [
  {
    key: 'server',
    label: 'Server',
    exportValue: (row) => row.server_code,
    class: 'row-pin',
    headerClass: 'row-pin',
  },
  {
    key: 'centre',
    label: 'Centre',
    value: (row) => row.centre ? `${row.centre.code} · ${row.centre.name}` : '—',
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12px] text-muted',
  },
  {
    key: 'hostname',
    label: 'Host',
    value: (row) => row.hostname || '—',
    headerClass: 'hidden lg:table-cell',
    class: 'hidden lg:table-cell font-mono text-[12px] text-muted',
  },
  { key: 'status', label: 'Status', value: (row) => row.status },
  {
    key: 'heartbeat',
    label: 'Last seen',
    value: (row) => formatWhen(row.last_heartbeat_at),
    headerClass: 'hidden sm:table-cell',
    class: 'hidden sm:table-cell text-[12px] text-muted',
  },
]

function formatWhen(value) {
  if (!value) return 'Never'
  try {
    return new Date(value).toLocaleString()
  } catch {
    return String(value)
  }
}

function statusTone(status) {
  if (status === 'active') return 'pill-ok'
  if (status === 'pending') return 'pill-warn'
  if (status === 'revoked') return 'pill-slate'
  return 'pill-warn'
}

function actions(row) {
  const items = []
  if (row.status === 'pending') {
    items.push({
      key: 'activate',
      label: 'Activate',
      icon: Power,
      onSelect: () => activateServer(row),
    })
  }
  if (row.status !== 'revoked') {
    items.push({
      key: 'revoke',
      label: 'Revoke',
      icon: ShieldOff,
      onSelect: () => revokeServer(row),
    })
  }
  return items
}

async function load(options = { resetPage: false }) {
  loading.value = true
  error.value = ''
  if (options.resetPage) page.value = 1
  try {
    const [serverPayload, centrePayload] = await Promise.all([
      api.centreServers({
        ...filters.value,
        page: page.value,
        per_page: perPage.value,
      }),
      api.centres({ per_page: 100 }),
    ])
    servers.value = serverPayload.data || []
    meta.value = serverPayload.meta || meta.value
    page.value = meta.value.current_page || page.value
    centres.value = centrePayload.data || []
    if (!form.value.centre_id && centres.value[0]) {
      form.value.centre_id = centres.value[0].id
    }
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

function openRegister() {
  issuedSecret.value = null
  form.value = {
    ...emptyForm(),
    centre_id: filters.value.centre_id || centres.value[0]?.id || '',
  }
  modal.value = 'register'
}

async function saveRegister() {
  if (!form.value.centre_id || !form.value.server_code) return
  saving.value = true
  error.value = ''
  issuedSecret.value = null
  try {
    const payload = await api.registerCentreServer(form.value.centre_id, {
      server_code: form.value.server_code,
      hostname: form.value.hostname || null,
      software_version: form.value.software_version || null,
    })
    issuedSecret.value = payload.data
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function activateServer(row) {
  saving.value = true
  error.value = ''
  try {
    await api.activateCentreServer(row.centre_id, row.id)
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function revokeServer(row) {
  saving.value = true
  error.value = ''
  try {
    await api.revokeCentreServer(row.centre_id, row.id, { notes: 'Revoked from Centre Servers' })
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
      title="Centre Servers"
      description="Register and manage Centre Runtime servers that sync packages and run exams at examination centres."
      :icon="Server"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load">
          <RefreshCw :size="14" /> Refresh
        </button>
        <button type="button" class="btn btn-primary" :disabled="!centres.length" @click="openRegister">
          <Plus :size="14" /> Register server
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <DataTable
      title="Servers"
      :hint="pageHint"
      filename="centre-servers"
      :columns="columns"
      :rows="servers"
      :loading="loading"
      :q="filters.q"
      :filters="filters"
      :selects="filterSelects"
      search-placeholder="Search server code, host, or client id"
      empty-title="No centre servers yet"
      empty-description="Register a Centre Runtime server against an examination centre to issue credentials."
      :server-meta="meta"
      @search="setFilter('q', $event)"
      @filter="setFilter"
      @page-change="goToPage"
      @per-page-change="changePerPage"
    >
      <template #cell-server="{ row }">
        <div class="flex items-start gap-2.5">
          <RowActions :menu-id="row.id" :label="row.server_code" :items="actions(row)" />
          <span class="min-w-0">
            <span class="block font-mono text-[12.5px] font-semibold text-ink">{{ row.server_code }}</span>
            <span class="mt-0.5 block font-mono text-[11px] text-muted">{{ row.client_id }}</span>
          </span>
        </div>
      </template>
      <template #cell-status="{ row }">
        <span class="status-pill" :class="statusTone(row.status)">{{ row.status }}</span>
      </template>
    </DataTable>

    <AppModal
      :open="modal === 'register'"
      :title="issuedSecret ? 'Server credentials' : 'Register centre server'"
      @close="modal = null; issuedSecret = null"
    >
      <form v-if="!issuedSecret" id="centre-server-form" class="stack-form" @submit.prevent="saveRegister">
        <label>
          Centre
          <select v-select2 v-model="form.centre_id" class="control" required>
            <option disabled value="">Select centre</option>
            <option v-for="c in centres" :key="c.id" :value="c.id">{{ c.code }} · {{ c.name }}</option>
          </select>
        </label>
        <label>Server code <input v-model="form.server_code" class="control" required maxlength="64" placeholder="e.g. CITY-01" /></label>
        <label>Hostname <input v-model="form.hostname" class="control" placeholder="Optional hostname" /></label>
        <label>Software version <input v-model="form.software_version" class="control" placeholder="0.1.0" /></label>
      </form>
      <div v-else class="space-y-3">
        <p class="text-[13px] text-muted">Store these credentials on the Centre Runtime. The secret is shown once.</p>
        <p class="rounded-panel border border-line bg-canvas/60 px-3 py-2 font-mono text-[11px] text-ink">
          client_id: {{ issuedSecret.client_id }}<br />
          client_secret: {{ issuedSecret.client_secret }}
          <span class="mt-1 block text-muted">{{ issuedSecret.secret_note }}</span>
        </p>
      </div>
      <template #footer>
        <button
          v-if="!issuedSecret"
          type="button"
          class="btn btn-secondary"
          @click="modal = null"
        >
          Cancel
        </button>
        <button
          v-if="!issuedSecret"
          type="submit"
          form="centre-server-form"
          class="btn btn-primary"
          :disabled="saving || !form.centre_id || !form.server_code"
        >
          {{ saving ? 'Registering…' : 'Register' }}
        </button>
        <button
          v-else
          type="button"
          class="btn btn-primary"
          @click="modal = null; issuedSecret = null"
        >
          Done
        </button>
      </template>
    </AppModal>
  </div>
</template>
