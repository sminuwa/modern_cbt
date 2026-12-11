<script setup>
import { computed, onMounted, ref } from 'vue'
import { CloudUpload, Package, RefreshCw } from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import RowActions from './RowActions.vue'

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const error = ref('')
const saving = ref(false)
const packages = ref([])
const page = ref(1)
const perPage = ref(15)
const meta = ref({ current_page: 1, last_page: 1, per_page: 15, total: 0, from: null, to: null })
const selected = ref(null)
const modal = ref(null)
const pendingDistribute = ref(null)

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return '0'
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

async function load(options = { resetPage: false }) {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    packages.value = []
    loading.value = false
    return
  }
  if (options.resetPage) page.value = 1
  try {
    const payload = await api.examinationPackages(collegeId.value, {
      page: page.value,
      per_page: perPage.value,
    })
    packages.value = payload.data || []
    meta.value = payload.meta || meta.value
    page.value = meta.value.current_page || page.value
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

function actions(row) {
  return [
    { key: 'view', label: 'View package', icon: Package, onSelect: () => openPackage(row) },
    {
      key: 'distribute',
      label: 'Mark distributed',
      icon: CloudUpload,
      onSelect: () => confirmDistribute(row),
    },
  ]
}

async function openPackage(row) {
  error.value = ''
  try {
    const payload = await api.examinationPackage(collegeId.value, row.id)
    selected.value = payload.data
    modal.value = 'detail'
  } catch (e) {
    error.value = e.message
  }
}

function confirmDistribute(row) {
  pendingDistribute.value = row
  modal.value = 'confirm-distribute'
}

async function distributeConfirmed() {
  const row = pendingDistribute.value
  if (!row) return
  saving.value = true
  error.value = ''
  try {
    await api.distributeExaminationPackage(collegeId.value, row.id)
    pendingDistribute.value = null
    if (modal.value === 'confirm-distribute') modal.value = null
    if (selected.value?.id === row.id) {
      const payload = await api.examinationPackage(collegeId.value, row.id)
      selected.value = payload.data
    }
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function statusTone(status) {
  if (status === 'distributed') return 'pill-ok'
  if (status === 'ready') return 'pill-azure'
  return 'pill-slate'
}

const columns = [
  {
    key: 'package',
    label: 'Package',
    exportValue: (row) =>
      `${row.title} (${row.examination?.title || row.examination_id})`,
    class: 'row-pin',
    headerClass: 'row-pin',
  },
  { key: 'version', label: 'Version', class: 'font-mono text-[12px] text-muted' },
  {
    key: 'item_count',
    label: 'Items',
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12px] text-muted',
  },
  { key: 'status', label: 'Status', value: (row) => row.status },
]
</script>

<template>
  <div>
    <PageHeader
      title="Exam Packages"
      description="Immutable signed distribution packages generated on publish."
      :icon="Package"
    >
      <template #actions>
        <button type="button" class="btn btn-secondary" @click="load">
          <RefreshCw :size="14" /> Refresh
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <DataTable
      title="Packages"
      :hint="pageHint"
      filename="exam-packages"
      :columns="columns"
      :rows="packages"
      :loading="loading"
      :show-search="false"
      empty-title="No packages yet"
      empty-description="Publish an approved examination to generate a signed package."
      :server-meta="meta"
      @page-change="goToPage"
      @per-page-change="changePerPage"
      @row-click="openPackage"
    >
      <template #cell-package="{ row }">
        <div class="flex items-start gap-2.5">
          <RowActions :menu-id="row.id" :label="row.title" :items="actions(row)" />
          <span class="min-w-0">
            <span class="block text-[12.5px] font-semibold text-ink">{{ row.title }}</span>
            <span class="mt-0.5 block font-mono text-[11px] text-muted">
              {{ row.examination?.title || row.examination_id }}
            </span>
          </span>
        </div>
      </template>
      <template #cell-status="{ row }">
        <span class="status-pill" :class="statusTone(row.status)">{{ row.status }}</span>
      </template>
    </DataTable>

    <AppModal :open="modal === 'detail'" title="Package details" size="lg" @close="modal = null">
      <div v-if="selected" class="space-y-3 text-[12px]">
        <p><b>Version</b> · {{ selected.version }}</p>
        <p><b>SHA-256</b> · <span class="font-mono break-all">{{ selected.content_sha256 }}</span></p>
        <p><b>Signature</b> · {{ selected.signature?.algorithm }} · {{ selected.signature?.key_id }}</p>
        <p><b>Candidate-safe</b> · {{ selected.candidate_safe ? 'yes' : 'no' }}</p>
        <div v-if="selected.assigned_centres?.length" class="rounded-panel border border-line p-3">
          <p class="mb-2 font-semibold text-ink">Assigned centres</p>
          <ul class="space-y-1">
            <li v-for="c in selected.assigned_centres" :key="c.id || c.code" class="text-muted">
              <b class="font-mono text-ink">{{ c.code }}</b> · {{ c.name }}
            </li>
          </ul>
        </div>
        <pre class="max-h-64 overflow-auto rounded-panel border border-line bg-canvas/50 p-3 font-mono text-[11px]">{{ JSON.stringify(selected.manifest, null, 2) }}</pre>
      </div>
      <template #footer>
        <button type="button" class="btn btn-secondary" @click="modal = null">Close</button>
        <button
          v-if="selected?.status === 'ready'"
          type="button"
          class="btn btn-primary"
          :disabled="saving"
          @click="confirmDistribute(selected)"
        >
          <CloudUpload :size="14" /> Mark distributed
        </button>
      </template>
    </AppModal>

    <AppModal :open="modal === 'confirm-distribute'" title="Mark package distributed?" @close="modal = null; pendingDistribute = null">
      <p class="modal-copy">
        Confirm that package
        <b>{{ pendingDistribute?.title || pendingDistribute?.examination?.title }}</b>
        has been delivered to centre runtimes. This action is recorded on the package.
      </p>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="modal = null; pendingDistribute = null">Cancel</button>
        <button type="button" class="btn btn-primary" :disabled="saving" @click="distributeConfirmed">
          {{ saving ? 'Updating…' : 'Mark distributed' }}
        </button>
      </template>
    </AppModal>
  </div>
</template>