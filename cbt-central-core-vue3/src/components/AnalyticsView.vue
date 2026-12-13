<script setup>
import { computed, onMounted, ref } from 'vue'
import { BarChart3, RefreshCw } from 'lucide-vue-next'
import { api } from '../api'
import PageHeader from './PageHeader.vue'

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const error = ref('')
const exams = ref([])
const summary = ref(null)
const filters = ref({
  examination_id: '',
  status: '',
  group_by: 'exam',
})

const overall = computed(() => summary.value?.overall || null)
const groups = computed(() => summary.value?.groups || [])

const groupOptions = [
  { value: 'exam', label: 'By examination' },
  { value: 'course', label: 'By course' },
  { value: 'department', label: 'By department' },
  { value: 'centre', label: 'By centre' },
]

async function loadExams() {
  if (!collegeId.value) {
    exams.value = []
    return
  }
  try {
    const payload = await api.examinations(collegeId.value, { per_page: 100 })
    exams.value = payload.data || []
  } catch {
    exams.value = []
  }
}

async function load() {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  summary.value = null
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    loading.value = false
    return
  }
  try {
    await loadExams()
    const payload = await api.reportsSummary(collegeId.value, {
      examination_id: filters.value.examination_id || undefined,
      status: filters.value.status || undefined,
      group_by: filters.value.group_by || 'exam',
    })
    summary.value = payload.data || null
  } catch (e) {
    error.value = e.message
  } finally {
    loading.value = false
  }
}

onMounted(load)

function fmt(n) {
  if (n === null || n === undefined || n === '') return '—'
  return Number(n).toLocaleString(undefined, { maximumFractionDigits: 2 })
}
</script>

<template>
  <div>
    <PageHeader
      title="Analytics"
      description="Pass/fail and score distribution from scored examination results."
      :icon="BarChart3"
    >
      <template #actions>
        <button type="button" class="btn btn-ghost" :disabled="loading" @click="load">
          <RefreshCw :size="15" :class="{ 'animate-spin': loading }" />
          Refresh
        </button>
      </template>
    </PageHeader>

    <p v-if="error" class="mb-4 rounded-lg border border-rose-200 bg-rose-50 px-3 py-2 text-[13px] text-rose-800">
      {{ error }}
    </p>

    <div class="mb-4 flex flex-wrap gap-3">
      <label class="text-[12px] text-muted">
        Exam
        <select v-model="filters.examination_id" class="ml-1 rounded border border-line bg-white px-2 py-1.5 text-[13px]" @change="load">
          <option value="">All</option>
          <option v-for="e in exams" :key="e.id" :value="e.id">{{ e.title }}</option>
        </select>
      </label>
      <label class="text-[12px] text-muted">
        Status
        <select v-model="filters.status" class="ml-1 rounded border border-line bg-white px-2 py-1.5 text-[13px]" @change="load">
          <option value="">All</option>
          <option value="provisional">Provisional</option>
          <option value="approved">Approved</option>
          <option value="published">Published</option>
        </select>
      </label>
      <label class="text-[12px] text-muted">
        Group
        <select v-model="filters.group_by" class="ml-1 rounded border border-line bg-white px-2 py-1.5 text-[13px]" @change="load">
          <option v-for="o in groupOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
        </select>
      </label>
    </div>

    <div v-if="overall" class="mb-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
      <div class="rounded-xl border border-line bg-white px-4 py-3">
        <p class="text-[11px] uppercase tracking-wide text-muted">Attempts</p>
        <p class="mt-1 font-display text-[22px] font-bold text-ink">{{ overall.total ?? 0 }}</p>
      </div>
      <div class="rounded-xl border border-line bg-white px-4 py-3">
        <p class="text-[11px] uppercase tracking-wide text-muted">Pass rate</p>
        <p class="mt-1 font-display text-[22px] font-bold text-ink">{{ fmt(overall.pass_rate) }}%</p>
        <p class="text-[12px] text-muted">≥ {{ overall.pass_threshold }}% · {{ overall.pass }}/{{ overall.fail }} fail</p>
      </div>
      <div class="rounded-xl border border-line bg-white px-4 py-3">
        <p class="text-[11px] uppercase tracking-wide text-muted">Average %</p>
        <p class="mt-1 font-display text-[22px] font-bold text-ink">{{ fmt(overall.average_percentage) }}</p>
      </div>
      <div class="rounded-xl border border-line bg-white px-4 py-3">
        <p class="text-[11px] uppercase tracking-wide text-muted">Workflow</p>
        <p class="mt-1 text-[13px] text-ink">
          {{ overall.published }} pub · {{ overall.approved }} appr · {{ overall.provisional }} prov
        </p>
      </div>
    </div>

    <div class="overflow-hidden rounded-xl border border-line bg-white">
      <table class="w-full text-left text-[13px]">
        <thead class="border-b border-line bg-slate-50 text-[11px] uppercase tracking-wide text-muted">
          <tr>
            <th class="px-4 py-2.5 font-medium">Group</th>
            <th class="px-4 py-2.5 font-medium">Total</th>
            <th class="px-4 py-2.5 font-medium">Pass</th>
            <th class="px-4 py-2.5 font-medium">Fail</th>
            <th class="px-4 py-2.5 font-medium">Pass %</th>
            <th class="px-4 py-2.5 font-medium">Avg %</th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="loading">
            <td colspan="6" class="px-4 py-8 text-center text-muted">Loading…</td>
          </tr>
          <tr v-else-if="!groups.length">
            <td colspan="6" class="px-4 py-8 text-center text-muted">No scored results for these filters.</td>
          </tr>
          <tr
            v-for="(g, i) in groups"
            :key="g.key ?? i"
            class="border-t border-line/80"
          >
            <td class="px-4 py-2.5 font-medium text-ink">{{ g.label }}</td>
            <td class="px-4 py-2.5">{{ g.total }}</td>
            <td class="px-4 py-2.5">{{ g.pass }}</td>
            <td class="px-4 py-2.5">{{ g.fail }}</td>
            <td class="px-4 py-2.5">{{ fmt(g.pass_rate) }}</td>
            <td class="px-4 py-2.5">{{ fmt(g.average_percentage) }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
