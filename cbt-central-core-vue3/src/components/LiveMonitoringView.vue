<script setup>
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { Activity, RefreshCw } from 'lucide-vue-next'
import { api } from '../api'
import PageHeader from './PageHeader.vue'

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const error = ref('')
const exams = ref([])
const examinationId = ref('')
const overview = ref(null)
const centres = ref([])
const activity = ref([])
const autoRefresh = ref(true)
let timer = null

const pageDescription = computed(() => {
  const base =
    'Near-live view from centre heartbeats and inbound sync. Workstation incidents stay on Centre Manager.'
  if (!overview.value?.generated_at) return base
  return `${base} Updated ${overview.value.generated_at}.`
})

async function loadExams() {
  if (!collegeId.value) {
    exams.value = []
    return
  }
  try {
    const payload = await api.examinations(collegeId.value, { per_page: 100, status: 'published' })
    const published = payload.data || []
    if (published.length) {
      exams.value = published
      return
    }
    const all = await api.examinations(collegeId.value, { per_page: 100 })
    exams.value = all.data || []
  } catch {
    exams.value = []
  }
}

async function load() {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    overview.value = null
    centres.value = []
    activity.value = []
    loading.value = false
    return
  }
  try {
    await loadExams()
    const params = {
      examination_id: examinationId.value || undefined,
    }
    const [ov, ctr, act] = await Promise.all([
      api.monitoringOverview(collegeId.value, params),
      api.monitoringCentres(collegeId.value, params),
      api.monitoringActivity(collegeId.value, { ...params, limit: 40 }),
    ])
    overview.value = ov.data || ov
    centres.value = ctr.data || []
    activity.value = act.data || []
  } catch (e) {
    error.value = e.message
  } finally {
    loading.value = false
  }
}

function startTimer() {
  stopTimer()
  if (!autoRefresh.value) return
  timer = setInterval(() => {
    load()
  }, 45000)
}

function stopTimer() {
  if (timer) {
    clearInterval(timer)
    timer = null
  }
}

onMounted(() => {
  load().finally(startTimer)
})

onUnmounted(stopTimer)

function connectivityTone(row) {
  if (row.online || row.connectivity === 'online') return 'pill-ok'
  if (row.connectivity === 'stale') return 'pill-warn'
  return 'pill-slate'
}

function entityTone(type) {
  const t = String(type || '').toLowerCase()
  if (t.includes('submission')) return 'pill-ok'
  if (t.includes('attendance')) return 'pill-azure'
  return 'pill-slate'
}
</script>

<template>
  <div>
    <PageHeader title="Live Monitoring" :description="pageDescription" :icon="Activity">
      <template #actions>
        <label class="flex items-center gap-2 text-[12px] text-muted">
          <input v-model="autoRefresh" type="checkbox" @change="startTimer" />
          Auto-refresh 45s
        </label>
        <button type="button" class="btn btn-secondary" :disabled="loading" @click="load">
          <RefreshCw :size="14" :class="{ 'animate-spin': loading }" />
          Refresh
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="module-error">{{ error }}</p>

    <div class="mb-4 flex flex-wrap gap-3">
      <label class="text-[12px] text-muted">
        Exam
        <select
          v-model="examinationId"
          class="ml-1 rounded border border-line bg-white px-2 py-1.5 text-[13px]"
          @change="load"
        >
          <option value="">All examinations</option>
          <option v-for="e in exams" :key="e.id" :value="e.id">{{ e.title }}</option>
        </select>
      </label>
    </div>

    <div v-if="overview" class="mb-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
      <div class="rounded-xl border border-line bg-white px-4 py-3">
        <p class="text-[11px] uppercase tracking-wide text-muted">Centres online</p>
        <p class="mt-1 font-display text-[22px] font-bold text-ink">
          {{ overview.centres_online ?? 0 }}
          <span class="text-[13px] font-normal text-muted">/ {{ overview.centres_total ?? 0 }}</span>
        </p>
        <p class="text-[12px] text-muted">{{ overview.centres_stale ?? 0 }} stale · window {{ overview.online_window_seconds ?? 300 }}s</p>
      </div>
      <div class="rounded-xl border border-line bg-white px-4 py-3">
        <p class="text-[11px] uppercase tracking-wide text-muted">Package pulls</p>
        <p class="mt-1 font-display text-[22px] font-bold text-ink">{{ overview.package_pulls ?? 0 }}</p>
        <p class="text-[12px] text-muted">{{ overview.package_acknowledgements ?? 0 }} acknowledgements</p>
      </div>
      <div class="rounded-xl border border-line bg-white px-4 py-3">
        <p class="text-[11px] uppercase tracking-wide text-muted">Inbound (1h)</p>
        <p class="mt-1 font-display text-[22px] font-bold text-ink">{{ overview.inbound_events_1h ?? 0 }}</p>
        <p class="text-[12px] text-muted">
          {{ overview.attendance_events_1h ?? 0 }} attendance · {{ overview.submission_events_1h ?? 0 }} submissions
        </p>
      </div>
      <div class="rounded-xl border border-line bg-white px-4 py-3">
        <p class="text-[11px] uppercase tracking-wide text-muted">Results today</p>
        <p class="mt-1 font-display text-[22px] font-bold text-ink">{{ overview.results_scored_today ?? 0 }}</p>
        <p class="text-[12px] text-muted">
          {{ overview.results_provisional ?? 0 }} provisional · {{ overview.results_total ?? 0 }} total
        </p>
      </div>
    </div>

    <p v-if="overview?.note" class="mb-4 text-[12px] text-muted">{{ overview.note }}</p>

    <div class="mb-5 overflow-hidden rounded-xl border border-line bg-white">
      <div class="border-b border-line px-4 py-2.5 text-[13px] font-semibold text-ink">Centres</div>
      <table class="w-full text-left text-[13px]">
        <thead class="border-b border-line bg-slate-50 text-[11px] uppercase tracking-wide text-muted">
          <tr>
            <th class="px-4 py-2.5 font-medium">Centre</th>
            <th class="px-4 py-2.5 font-medium">Link</th>
            <th class="px-4 py-2.5 font-medium">Last seen</th>
            <th class="px-4 py-2.5 font-medium">Pulls</th>
            <th class="px-4 py-2.5 font-medium">Attendance</th>
            <th class="px-4 py-2.5 font-medium">Scored</th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="loading && !centres.length">
            <td colspan="6" class="px-4 py-8 text-center text-muted">Loading…</td>
          </tr>
          <tr v-else-if="!centres.length">
            <td colspan="6" class="px-4 py-8 text-center text-muted">No centres authorized for this college.</td>
          </tr>
          <tr v-for="c in centres" :key="c.id" class="border-t border-line/80">
            <td class="px-4 py-2.5">
              <div class="font-medium text-ink">{{ c.name }}</div>
              <div class="text-[12px] text-muted">{{ c.code }}</div>
            </td>
            <td class="px-4 py-2.5">
              <span class="status-pill" :class="connectivityTone(c)">{{ c.connectivity || (c.online ? 'online' : 'stale') }}</span>
            </td>
            <td class="px-4 py-2.5 text-[12px] text-muted">{{ c.last_seen_at || '—' }}</td>
            <td class="px-4 py-2.5">{{ c.package_pulls ?? 0 }}</td>
            <td class="px-4 py-2.5">{{ c.attendance_events ?? 0 }}</td>
            <td class="px-4 py-2.5">{{ c.results_scored ?? 0 }}</td>
          </tr>
        </tbody>
      </table>
    </div>

    <div class="overflow-hidden rounded-xl border border-line bg-white">
      <div class="border-b border-line px-4 py-2.5 text-[13px] font-semibold text-ink">Recent activity</div>
      <table class="w-full text-left text-[13px]">
        <thead class="border-b border-line bg-slate-50 text-[11px] uppercase tracking-wide text-muted">
          <tr>
            <th class="px-4 py-2.5 font-medium">When</th>
            <th class="px-4 py-2.5 font-medium">Type</th>
            <th class="px-4 py-2.5 font-medium">Centre</th>
            <th class="px-4 py-2.5 font-medium">Candidate</th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="!activity.length">
            <td colspan="4" class="px-4 py-8 text-center text-muted">No inbound sync events yet.</td>
          </tr>
          <tr v-for="row in activity" :key="row.event_id" class="border-t border-line/80">
            <td class="px-4 py-2.5 text-[12px] text-muted">{{ row.created_at }}</td>
            <td class="px-4 py-2.5">
              <span class="status-pill" :class="entityTone(row.entity_type)">{{ row.entity_type }}</span>
            </td>
            <td class="px-4 py-2.5">{{ row.centre_label || row.centre_id }}</td>
            <td class="px-4 py-2.5">{{ row.candidate_number || '—' }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
