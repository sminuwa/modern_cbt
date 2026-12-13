<script setup>
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import {
  ArrowLeft, CalendarDays, Check, ChevronLeft, ChevronRight, ClipboardCheck, CloudUpload,
  Eye, Layers3, MapPinned, Package, Plus, RefreshCw, Send, Settings2, Shuffle, Trash2,
  Undo2, UserMinus, UserCheck, UserPlus,
} from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import DateTimePicker from './DateTimePicker.vue'
import PageHeader from './PageHeader.vue'
import PanelCard from './PanelCard.vue'
import ImportExamCandidatesForm from './ImportExamCandidatesForm.vue'
import RowActions from './RowActions.vue'

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const error = ref('')
const notice = ref('')
const saving = ref(false)
const exams = ref([])
const academic = ref({ courses: [], sessions: [], semesters: [], departments: [] })
const banks = ref([])
const topics = ref([])
const availableCentres = ref([])
const selectedCentreIds = ref([])
const bankQuestions = ref([])
const bankQuestionQ = ref('')
const bankQuestionPage = ref(1)
const bankQuestionMeta = ref({ current_page: 1, last_page: 1, total: 0 })
const filters = ref({ q: '', status: '', purpose: '' })
const page = ref(1)
const perPage = ref(10)
const meta = ref({ current_page: 1, last_page: 1, per_page: 10, total: 0, from: null, to: null })
const screen = ref('list') // list | configure | preview
const form = ref(emptyForm())
const selected = ref(null)
const detail = ref(null)
const preview = ref(null)
const isNewExam = ref(false)
const pickIds = ref([])
const poolForm = ref({ bank_id: '', topic_id: '', difficulty: '', pick_count: 5, marks_each: 1, title: '' })
const configureStep = ref('settings')
const modal = ref(null)
const deleteTarget = ref(null)
const unpublishTarget = ref(null)
const packageDetail = ref(null)
const pendingDistribute = ref(null)
const workflowMode = ref('approval')
const rosterCount = ref(0)
const rosterIds = ref([])
const registeredRows = ref([])
const registerForm = ref(emptyRegisterForm())
const importParsedCount = computed(() => parseRegistrationNumbers(registerForm.value.numbers_text).length)

const isDirectWorkflow = computed(() => workflowMode.value === 'direct')
const finishActionLabel = computed(() => {
  if (isDirectWorkflow.value) {
    return saving.value ? 'Publishing…' : 'Publish exam'
  }
  if (detail.value?.status === 'returned') {
    return saving.value ? 'Submitting…' : 'Resubmit'
  }
  return saving.value ? 'Submitting…' : 'Submit for review'
})
const finishReadyLabel = computed(() =>
  isDirectWorkflow.value
    ? 'Ready to publish.'
    : 'Ready to submit for review.',
)

const PURPOSE_OPTIONS = [
  { value: 'academic', label: 'Academic' },
  { value: 'professional', label: 'Professional' },
  { value: 'promotional', label: 'Promotional' },
  { value: 'other', label: 'Other' },
]

const CONFIGURE_STEPS = [
  { id: 'settings', title: 'Configuration', hint: 'Purpose, title, schedule, duration, and shuffle rules', icon: Settings2, optional: false },
  { id: 'centres', title: 'Venue', hint: 'Confirm the exam venue', icon: MapPinned, optional: false },
  { id: 'questions', title: 'Questions', hint: 'Add fixed questions from banks', icon: Layers3, optional: false },
  { id: 'pools', title: 'Pools', hint: 'Optional random selection pools', icon: Shuffle, optional: true },
  { id: 'candidates', title: 'Candidates', hint: 'Import registration numbers for this paper', icon: UserPlus, optional: true },
  { id: 'review', title: 'Review', hint: 'Confirm paper and finish', icon: ClipboardCheck, optional: false },
]

function emptyRegisterForm() {
  return {
    examination_id: '',
    numbers_text: '',
  }
}

function parseRegistrationNumbers(text) {
  const seen = new Set()
  const out = []
  for (const part of String(text || '').split(/[\n,;\t]+/)) {
    const n = part.trim()
    if (!n) continue
    const key = n.toLowerCase()
    if (seen.has(key)) continue
    seen.add(key)
    out.push(n)
  }
  return out
}

function emptyForm() {
  return {
    title: '',
    purpose: 'academic',
    description: '',
    instructions: '',
    course_id: '',
    department_id: '',
    session_id: '',
    semester_id: '',
    duration_minutes: 60,
    negative_marking: false,
    negative_mark_value: 0,
    attempt_limit: 1,
    shuffle_questions: true,
    shuffle_options: true,
    starts_at: '',
    ends_at: '',
  }
}

function purposeLabel(purpose) {
  return PURPOSE_OPTIONS.find((p) => p.value === purpose)?.label || purpose || 'Academic'
}

const isAcademicPurpose = computed(() => (form.value.purpose || 'academic') === 'academic')

const filterSelects = computed(() => [
  {
    key: 'purpose',
    label: 'Purpose',
    options: PURPOSE_OPTIONS,
  },
  {
    key: 'status',
    label: 'Status',
    options: [
      { value: 'draft', label: 'Draft' },
      { value: 'submitted', label: 'Submitted' },
      { value: 'in_review', label: 'In review' },
      { value: 'approved', label: 'Approved' },
      { value: 'published', label: 'Published' },
    ],
  },
])

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return '0'
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

const sectionItems = computed(() => {
  if (!detail.value) return []
  return (detail.value.sections || []).flatMap((s) =>
    (s.items || []).map((item) => ({ ...item, section_title: s.title })),
  )
})

function examActions(row) {
  const items = [
    { key: 'open', label: 'Open exam', icon: CalendarDays, onSelect: () => openDetail(row) },
    { key: 'preview', label: 'Preview', icon: Eye, onSelect: () => openPreview(row) },
    {
      key: 'register',
      label: 'Import candidates',
      icon: UserPlus,
      onSelect: () => goRegisterForExam(row),
    },
  ]
  if (
    isDirectWorkflow.value
    && ['draft', 'submitted', 'in_review', 'returned'].includes(row.status)
  ) {
    items.push({
      key: 'publish',
      label: 'Publish',
      icon: Send,
      onSelect: () => publishExamRow(row),
    })
  }
  if (row.status === 'published' || (row.centre_pull?.packages || 0) > 0) {
    items.push({
      key: 'view-package',
      label: 'View package',
      icon: Package,
      onSelect: () => openExamPackage(row),
    })
    items.push({
      key: 'distribute',
      label: 'Mark distributed',
      icon: CloudUpload,
      onSelect: () => confirmDistributeExam(row),
    })
  }
  if (row.status === 'published') {
    items.push({
      key: 'unpublish',
      label: 'Unpublish',
      icon: Undo2,
      danger: true,
      onSelect: () => askUnpublish(row),
    })
  }
  items.push({
    key: 'delete',
    label: 'Delete',
    icon: Trash2,
    danger: true,
    onSelect: () => askDelete(row),
  })
  return items
}

async function latestPackageForExam(examId) {
  const payload = await api.examinationPackages(collegeId.value, {
    examination_id: examId,
    per_page: 1,
    page: 1,
  })
  return (payload.data || [])[0] || null
}

async function openExamPackage(row) {
  if (!row?.id) return
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    const latest = await latestPackageForExam(row.id)
    if (!latest?.id) {
      error.value = 'No signed package for this exam yet. Publish the exam first.'
      return
    }
    const payload = await api.examinationPackage(collegeId.value, latest.id)
    packageDetail.value = payload.data
    modal.value = 'package'
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function confirmDistributeExam(row) {
  if (!row?.id) return
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    const latest = await latestPackageForExam(row.id)
    if (!latest?.id) {
      error.value = 'No signed package for this exam yet. Publish the exam first.'
      return
    }
    if (latest.status === 'distributed') {
      notice.value = 'Package is already marked distributed.'
      return
    }
    pendingDistribute.value = latest
    modal.value = 'confirm-distribute'
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function distributeConfirmed() {
  const row = pendingDistribute.value
  if (!row?.id) return
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    await api.distributeExaminationPackage(collegeId.value, row.id)
    pendingDistribute.value = null
    modal.value = null
    if (packageDetail.value?.id === row.id) {
      const payload = await api.examinationPackage(collegeId.value, row.id)
      packageDetail.value = payload.data
    }
    notice.value = 'Package marked distributed.'
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function goRegisterForExam(row, options = {}) {
  if (!row?.id) return
  const ok = await openDetail(row, { step: 'candidates' })
  if (!ok) return
  if (options.openModal !== false) await openRegisterModal()
}

async function loadRosterCount(examId) {
  if (!collegeId.value || !examId) {
    rosterCount.value = 0
    rosterIds.value = []
    registeredRows.value = []
    return
  }
  try {
    const payload = await api.registrations(collegeId.value, {
      examination_id: examId,
      per_page: 100,
      page: 1,
    })
    const rows = [...(payload.data || [])]
    const last = payload.meta?.last_page || 1
    if (last > 1) {
      const pages = await Promise.all(
        Array.from({ length: Math.min(last - 1, 4) }, (_, i) =>
          api.registrations(collegeId.value, {
            examination_id: examId,
            per_page: 100,
            page: i + 2,
          }),
        ),
      )
      for (const p of pages) rows.push(...(p.data || []))
    }
    registeredRows.value = rows
    const active = rows.filter((r) => r.status === 'registered')
    rosterCount.value = active.length
    rosterIds.value = [...new Set(
      active.map((r) => r.candidate_id || r.candidate?.id).filter(Boolean),
    )]
  } catch {
    rosterCount.value = 0
    rosterIds.value = []
    registeredRows.value = []
  }
}

function registrationActions(row) {
  if (row.status === 'registered') {
    return [
      {
        key: 'drop',
        label: 'Drop registration',
        icon: UserMinus,
        danger: true,
        onSelect: () => setExamRegistrationStatus(row, 'dropped'),
      },
      {
        key: 'block',
        label: 'Block',
        icon: UserMinus,
        danger: true,
        onSelect: () => setExamRegistrationStatus(row, 'blocked'),
      },
    ]
  }
  return [
    {
      key: 'restore',
      label: 'Mark registered',
      icon: UserCheck,
      onSelect: () => setExamRegistrationStatus(row, 'registered'),
    },
  ]
}

async function setExamRegistrationStatus(row, status) {
  error.value = ''
  notice.value = ''
  try {
    await api.updateRegistration(collegeId.value, row.id, { status })
    notice.value = status === 'registered'
      ? 'Marked registered.'
      : status === 'dropped'
        ? 'Registration dropped.'
        : `Marked ${status}.`
    if (detail.value?.id) await loadRosterCount(detail.value.id)
  } catch (e) {
    error.value = e.message
  }
}

function registrationStatusLabel(status) {
  if (status === 'registered') return 'Registered'
  return status || '—'
}

async function openRegisterModal() {
  if (!detail.value?.id) return
  error.value = ''
  notice.value = ''
  await loadRosterCount(detail.value.id)
  registerForm.value = {
    ...emptyRegisterForm(),
    examination_id: detail.value.id,
  }
  modal.value = 'register'
}

async function saveExamRegistrations() {
  if (!detail.value?.id) return
  const numbers = parseRegistrationNumbers(registerForm.value.numbers_text)
  if (!numbers.length) {
    error.value = 'Enter at least one registration number.'
    return
  }
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    const payload = await api.bulkRegister(collegeId.value, {
      mode: 'open',
      examination_id: detail.value.id,
      candidate_numbers: numbers,
    })
    modal.value = null
    await loadRosterCount(detail.value.id)
    const created = payload.data?.created ?? 0
    const skipped = payload.data?.skipped ?? 0
    const missing = payload.data?.missing ?? 0
    const missingNumbers = payload.data?.missing_numbers || []
    const requested = payload.data?.requested ?? numbers.length
    const bits = [`Registered ${created} of ${requested}`]
    if (skipped) bits.push(`${skipped} already registered`)
    if (missing) {
      bits.push(
        missingNumbers.length
          ? `${missing} not found (${missingNumbers.slice(0, 5).join(', ')}${missingNumbers.length > 5 ? '…' : ''})`
          : `${missing} not found`,
      )
    }
    notice.value = `${bits.join(' · ')}.`
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function publishExamRow(row) {
  if (!row?.id) return
  saving.value = true
  error.value = ''
  try {
    await ensureWorkflowMode()
    await api.publishExamination(collegeId.value, row.id, { direct: true })
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function askUnpublish(row) {
  unpublishTarget.value = row
  modal.value = 'unpublish'
  error.value = ''
  notice.value = ''
}

function closeUnpublishModal() {
  modal.value = null
  unpublishTarget.value = null
}

async function confirmUnpublish() {
  if (!unpublishTarget.value?.id) return
  const examId = unpublishTarget.value.id
  const title = unpublishTarget.value.title
  const stayOnDetail = screen.value === 'configure' && detail.value?.id === examId
  const step = configureStep.value
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    await api.unpublishExamination(collegeId.value, examId)
    notice.value = `"${title}" unpublished. Packages withdrawn from centre feed.`
    closeUnpublishModal()
    await load()
    if (stayOnDetail) {
      await openDetail({ id: examId }, { skipLocation: true, step, keepStep: true })
    }
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function askDelete(row) {
  deleteTarget.value = row
  modal.value = 'delete'
  error.value = ''
}

function closeDeleteModal() {
  modal.value = null
  deleteTarget.value = null
}

async function confirmDelete() {
  if (!deleteTarget.value?.id) return
  saving.value = true
  error.value = ''
  try {
    await api.deleteExamination(collegeId.value, deleteTarget.value.id)
    const deletedId = deleteTarget.value.id
    closeDeleteModal()
    if (detail.value?.id === deletedId) {
      detail.value = null
      selected.value = null
      screen.value = 'list'
      syncExamLocation({ replace: true })
    }
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function load(options = { resetPage: false }) {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    exams.value = []
    loading.value = false
    return
  }
  if (options.resetPage) page.value = 1
  try {
    const [examPayload, academicPayload, bankPayload, centresPayload, workflowPayload] =
      await Promise.all([
        api.examinations(collegeId.value, {
          ...filters.value,
          page: page.value,
          per_page: perPage.value,
        }),
        api.academic(collegeId.value, { options: 1 }),
        api.questionBanks(collegeId.value, { options: 1 }),
        api.collegeCentres(collegeId.value),
        api.examinationWorkflow(collegeId.value).catch(() => null),
      ])
    exams.value = examPayload.data || []
    meta.value = examPayload.meta || meta.value
    page.value = meta.value.current_page || page.value
    academic.value = academicPayload.data || academic.value
    banks.value = bankPayload.data?.banks || []
    topics.value = bankPayload.data?.topics || []
    availableCentres.value = centresPayload.data || []
    workflowMode.value = workflowPayload?.data?.mode || workflowMode.value || 'approval'
    ensureHomeCentreSelected()
  } catch (e) {
    error.value = e.message
  } finally {
    loading.value = false
  }
}

function examRouteFromLocation() {
  const parts = window.location.pathname.replace(/^\/+|\/+$/g, '').split('/').filter(Boolean)
  if (parts[0] !== 'exams') return { kind: 'list' }
  if (!parts[1]) return { kind: 'list' }
  if (parts[1] === 'new' || parts[1] === 'create') {
    const step = CONFIGURE_STEPS.find((s) => s.id === parts[2])?.id || 'settings'
    return { kind: 'new', step }
  }
  if (parts[2] === 'preview') return { kind: 'preview', id: parts[1] }
  const step = CONFIGURE_STEPS.find((s) => s.id === parts[2])?.id || 'settings'
  return { kind: 'configure', id: parts[1], step }
}

function syncExamLocation({ replace = false } = {}) {
  let next = '/exams'
  if (screen.value === 'configure' && isNewExam.value && !detail.value?.id) {
    next = `/exams/new/${configureStep.value || 'settings'}`
  } else if (screen.value === 'configure' && detail.value?.id) {
    next = `/exams/${detail.value.id}/${configureStep.value || 'settings'}`
  } else if (screen.value === 'preview') {
    const id = detail.value?.id || preview.value?.id || selected.value?.id
    if (id) next = `/exams/${id}/preview`
  }
  if (window.location.pathname === next) return
  const url = `${next}${window.location.search}`
  if (replace) window.history.replaceState({ nav: 'Exams' }, '', url)
  else window.history.pushState({ nav: 'Exams' }, '', url)
}

async function restoreFromLocation() {
  const route = examRouteFromLocation()
  if (route.kind === 'list') {
    screen.value = 'list'
    detail.value = null
    selected.value = null
    preview.value = null
    isNewExam.value = false
    return
  }
  if (route.kind === 'new') {
    openCreate({ skipLocation: true, step: route.step })
    return
  }
  if (route.kind === 'configure' || route.kind === 'preview') {
    const sameExam = detail.value?.id === route.id && screen.value === 'configure'
    const ok = sameExam || (await openDetail({ id: route.id }, {
      skipLocation: true,
      keepStep: true,
      step: route.step,
    }))
    if (!ok && !sameExam) return
    if (route.kind === 'preview') {
      await openPreview({ id: route.id }, { skipLocation: true })
      return
    }
    screen.value = 'configure'
    configureStep.value = route.step || 'settings'
    syncExamLocation({ replace: true })
  }
}

async function onExamLocationChange() {
  const root = window.location.pathname.replace(/^\/+|\/+$/g, '').split('/')[0]
  if (root !== 'exams') return
  await restoreFromLocation()
}

async function consumeExamQueryDeepLink() {
  const params = new URLSearchParams(window.location.search)
  const examId = params.get('examination_id') || ''
  const openRegister = params.get('register') === '1'
  if (!examId) return false
  window.history.replaceState(window.history.state, '', window.location.pathname)
  const ok = await openDetail({ id: examId }, { step: 'candidates' })
  if (ok && openRegister) await openRegisterModal()
  return ok
}

onMounted(async () => {
  await load()
  const usedQuery = await consumeExamQueryDeepLink()
  if (!usedQuery) await restoreFromLocation()
  window.addEventListener('popstate', onExamLocationChange)
  window.addEventListener('cbt:navigate', onExamLocationChange)
})

onBeforeUnmount(() => {
  window.removeEventListener('popstate', onExamLocationChange)
  window.removeEventListener('cbt:navigate', onExamLocationChange)
})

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

function backToList() {
  screen.value = 'list'
  detail.value = null
  selected.value = null
  preview.value = null
  isNewExam.value = false
  error.value = ''
  syncExamLocation()
  load()
}

function backFromPreview() {
  if (detail.value) {
    screen.value = 'configure'
    preview.value = null
    if (!CONFIGURE_STEPS.some((s) => s.id === configureStep.value)) {
      configureStep.value = 'review'
    }
    syncExamLocation()
    return
  }
  backToList()
}

const configureStepMeta = computed(
  () => CONFIGURE_STEPS.find((s) => s.id === configureStep.value) || CONFIGURE_STEPS[0],
)

const configureStepIndex = computed(() =>
  Math.max(0, CONFIGURE_STEPS.findIndex((s) => s.id === configureStep.value)),
)

const allPools = computed(() => {
  if (!detail.value) return []
  return [
    ...(detail.value.pools || []),
    ...(detail.value.sections || []).flatMap((s) => s.pools || []),
  ]
})

const selectedCourseLabel = computed(() => {
  const course = academic.value.courses.find((c) => c.id === form.value.course_id)
  return course ? `${course.code} · ${course.name}` : 'Not set'
})

const homeCentre = computed(() => {
  const owned = availableCentres.value.find((c) => c.type === 'college_owned')
  return owned || availableCentres.value[0] || null
})

const selectedCentreLabels = computed(() =>
  selectedCentreIds.value
    .map((id) => availableCentres.value.find((c) => c.id === id))
    .filter(Boolean)
    .map((c) => `${c.code} · ${c.name}`),
)

function ensureHomeCentreSelected() {
  if (selectedCentreIds.value.length) return
  if (homeCentre.value?.id) {
    selectedCentreIds.value = [homeCentre.value.id]
  }
}

function toDatetimeLocal(value) {
  if (!value) return ''
  const d = new Date(value)
  if (Number.isNaN(d.getTime())) {
    return String(value).slice(0, 16)
  }
  const pad = (n) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`
}

function toApiDateTime(local) {
  const raw = String(local || '').trim()
  if (!raw) return null
  // Keep wall-clock datetime; API treats datetime-local as UTC wall time.
  if (/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/.test(raw)) return `${raw}:00`
  if (/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}/.test(raw)) return raw.slice(0, 19)
  const d = new Date(raw)
  if (Number.isNaN(d.getTime())) return null
  return toDatetimeLocal(d)
}

function formatSchedule(value) {
  if (!value) return '—'
  const d = new Date(value)
  if (Number.isNaN(d.getTime())) return String(value)
  return d.toLocaleString(undefined, {
    dateStyle: 'medium',
    timeStyle: 'short',
  })
}

function configureStepComplete(stepId) {
  if (stepId === 'settings') {
    const base = Boolean(
      form.value.title?.trim()
      && form.value.duration_minutes
      && form.value.starts_at
      && detail.value?.id,
    )
    if (!isAcademicPurpose.value) return base
    return Boolean(
      base
      && form.value.course_id
      && form.value.session_id
      && form.value.semester_id,
    )
  }
  if (stepId === 'centres') return selectedCentreIds.value.length > 0 || Boolean(homeCentre.value)
  if (stepId === 'questions') {
    return sectionItems.value.length > 0 || allPools.value.length > 0
  }
  if (stepId === 'pools') return allPools.value.length > 0
  if (stepId === 'candidates') return rosterCount.value > 0
  if (stepId === 'review') {
    return Boolean(detail.value?.validation?.ok)
  }
  return false
}

function sectionStatus(stepId) {
  const step = CONFIGURE_STEPS.find((s) => s.id === stepId)
  if (configureStepComplete(stepId)) {
    return { label: 'Done', tone: 'pill-ok', state: 'done' }
  }
  if (step?.optional) {
    return { label: 'Optional', tone: 'pill-slate', state: 'optional' }
  }
  return { label: 'To do', tone: 'pill-warn', state: 'todo' }
}

function configureStepState(stepId) {
  if (configureStep.value === stepId) return 'current'
  return sectionStatus(stepId).state
}

function sectionTabDisabled(stepId) {
  if (stepId === 'settings') return false
  return !detail.value?.id
}

const requiredConfigureSteps = computed(() => CONFIGURE_STEPS.filter((s) => !s.optional))

const wizardProgress = computed(() => {
  const steps = requiredConfigureSteps.value
  if (!steps.length) return 0
  const filled = steps.filter((s) => configureStepComplete(s.id)).length
  return Math.round((filled / steps.length) * 100)
})

const setupStatus = computed(() => {
  if (isNewExam.value && !detail.value) {
    return { label: 'New · not saved yet', className: 'pill-slate' }
  }
  const status = detail.value?.status || 'draft'
  if (!['draft', 'returned'].includes(status)) {
    return { label: status, className: statusTone(status) }
  }
  if (detail.value?.validation?.ok) {
    if (isDirectWorkflow.value) {
      return {
        label: status === 'returned' ? 'Returned · ready to publish' : 'Draft · ready to publish',
        className: 'pill-ok',
      }
    }
    return {
      label: status === 'returned' ? 'Returned · ready to resubmit' : 'Draft · ready to submit',
      className: 'pill-ok',
    }
  }
  return {
    label: status === 'returned' ? 'Returned · incomplete' : 'Draft · incomplete',
    className: 'pill-warn',
  }
})

const wizardTitle = computed(() => {
  const title = form.value.title?.trim() || detail.value?.title?.trim()
  return title || 'New examination'
})

async function persistCurrentStep(options = {}) {
  if (!isEditable.value) return true
  if (configureStep.value !== 'settings' && configureStep.value !== 'centres') {
    return true
  }
  ensureHomeCentreSelected()
  return saveSettings(options)
}

async function goConfigureStep(stepId) {
  if (!CONFIGURE_STEPS.some((s) => s.id === stepId)) return
  if (stepId === configureStep.value) return
  if (sectionTabDisabled(stepId)) {
    error.value = 'Save Configuration first to unlock the other sections.'
    return
  }
  const ok = await persistCurrentStep({ quiet: true })
  if (!ok) return
  configureStep.value = stepId
  if (stepId === 'candidates' && detail.value?.id) {
    await loadRosterCount(detail.value.id)
  }
  syncExamLocation()
}

async function saveCurrentSection() {
  const ok = await persistCurrentStep({ quiet: false })
  if (!ok) return
  notice.value = configureStep.value === 'centres'
    ? 'Venue saved.'
    : 'Configuration saved.'
}

function openCreate(options = {}) {
  selected.value = null
  detail.value = null
  preview.value = null
  isNewExam.value = true
  rosterCount.value = 0
  rosterIds.value = []
  registeredRows.value = []
  notice.value = ''
  selectedCentreIds.value = homeCentre.value?.id ? [homeCentre.value.id] : []
  form.value = {
    ...emptyForm(),
    purpose: 'academic',
    course_id: academic.value.courses[0]?.id || '',
    department_id: academic.value.departments[0]?.id || '',
    session_id: academic.value.sessions.find((s) => s.is_current)?.id || academic.value.sessions[0]?.id || '',
    semester_id: academic.value.semesters[0]?.id || '',
  }
  configureStep.value = options.step && CONFIGURE_STEPS.some((s) => s.id === options.step)
    ? options.step
    : 'settings'
  // Unsaved exams only live on Settings until the first save creates a draft.
  if (!detail.value && configureStep.value !== 'settings') {
    configureStep.value = 'settings'
  }
  error.value = ''
  screen.value = 'configure'
  if (!options.skipLocation) syncExamLocation()
}

function onPurposeChange() {
  if (isAcademicPurpose.value) {
    if (!form.value.session_id) {
      form.value.session_id = academic.value.sessions.find((s) => s.is_current)?.id
        || academic.value.sessions[0]?.id
        || ''
    }
    if (!form.value.semester_id) {
      form.value.semester_id = academic.value.semesters[0]?.id || ''
    }
    return
  }
  form.value.session_id = ''
  form.value.semester_id = ''
}

async function openDetail(row, options = {}) {
  error.value = ''
  const id = row?.id
  if (!id) return false
  try {
    const payload = await api.examination(collegeId.value, id)
    detail.value = payload.data
    selected.value = row
    isNewExam.value = false
    form.value = {
      title: detail.value.title,
      purpose: detail.value.purpose || 'academic',
      description: detail.value.description || '',
      instructions: detail.value.instructions || '',
      course_id: detail.value.course_id || '',
      department_id: detail.value.department_id || '',
      session_id: detail.value.session_id || '',
      semester_id: detail.value.semester_id || '',
      duration_minutes: detail.value.duration_minutes || 60,
      negative_marking: !!detail.value.negative_marking,
      negative_mark_value: detail.value.negative_mark_value || 0,
      attempt_limit: detail.value.attempt_limit || 1,
      shuffle_questions: !!detail.value.shuffle_questions,
      shuffle_options: !!detail.value.shuffle_options,
      starts_at: toDatetimeLocal(detail.value.starts_at),
      ends_at: toDatetimeLocal(detail.value.ends_at),
    }
    selectedCentreIds.value = (detail.value.assigned_centres || [])
      .map((c) => c.id)
      .filter(Boolean)
    ensureHomeCentreSelected()
    poolForm.value.bank_id = banks.value[0]?.id || ''
    bankQuestionQ.value = ''
    bankQuestionPage.value = 1
    bankQuestions.value = []
    if (options.step && CONFIGURE_STEPS.some((s) => s.id === options.step)) {
      configureStep.value = options.step
    } else if (!options.keepStep) {
      configureStep.value = 'settings'
    }
    screen.value = 'configure'
    await loadRosterCount(detail.value.id)
    if (!options.skipLocation) syncExamLocation()
    return true
  } catch (e) {
    error.value = e.message
    isNewExam.value = false
    screen.value = 'list'
    if (!options.skipLocation) syncExamLocation({ replace: true })
    return false
  }
}

async function openPreview(row, options = {}) {
  error.value = ''
  try {
    const id = row?.id || detail.value?.id
    if (!id) return
    const payload = await api.examinationPreview(collegeId.value, id, { shuffle: 1 })
    preview.value = payload.data
    screen.value = 'preview'
    if (!options.skipLocation) syncExamLocation()
  } catch (e) {
    error.value = e.message
  }
}

function onCourseChange() {
  const course = academic.value.courses.find((c) => c.id === form.value.course_id)
  form.value.department_id = course?.department_id || form.value.department_id || ''
}

function buildBody() {
  const academic = isAcademicPurpose.value
  return {
    title: form.value.title,
    purpose: form.value.purpose || 'academic',
    description: form.value.description || null,
    instructions: form.value.instructions || null,
    course_id: form.value.course_id || null,
    department_id: form.value.department_id || null,
    session_id: academic ? (form.value.session_id || null) : null,
    semester_id: academic ? (form.value.semester_id || null) : null,
    duration_minutes: Number(form.value.duration_minutes) || 60,
    negative_marking: !!form.value.negative_marking,
    negative_mark_value: Number(form.value.negative_mark_value) || 0,
    attempt_limit: Number(form.value.attempt_limit) || 1,
    shuffle_questions: !!form.value.shuffle_questions,
    shuffle_options: !!form.value.shuffle_options,
    starts_at: toApiDateTime(form.value.starts_at),
    ends_at: toApiDateTime(form.value.ends_at),
    assigned_centres: (() => {
      const ids = selectedCentreIds.value.length
        ? selectedCentreIds.value
        : (homeCentre.value?.id ? [homeCentre.value.id] : [])
      return ids
        .map((id) => availableCentres.value.find((c) => c.id === id))
        .filter(Boolean)
        .map((c) => ({ id: c.id, code: c.code, name: c.name }))
    })(),
  }
}

function assertSettingsReady(options = {}) {
  if (!form.value.title?.trim()) {
    if (!options.quiet) error.value = 'Title is required before saving this draft.'
    configureStep.value = 'settings'
    syncExamLocation()
    return false
  }
  if (!form.value.duration_minutes) {
    if (!options.quiet) error.value = 'Duration is required.'
    configureStep.value = 'settings'
    syncExamLocation()
    return false
  }
  if (!form.value.starts_at) {
    if (!options.quiet) error.value = 'Examination start date and time are required.'
    configureStep.value = 'settings'
    syncExamLocation()
    return false
  }
  if (form.value.ends_at && form.value.ends_at < form.value.starts_at) {
    if (!options.quiet) error.value = 'End date/time must be on or after the start.'
    configureStep.value = 'settings'
    syncExamLocation()
    return false
  }
  if (isAcademicPurpose.value) {
    if (!form.value.course_id || !form.value.session_id || !form.value.semester_id) {
      if (!options.quiet) {
        error.value = 'Academic exams need a course, session, and semester.'
      }
      configureStep.value = 'settings'
      syncExamLocation()
      return false
    }
  }
  return true
}

async function saveSettings(options = {}) {
  if (!assertSettingsReady(options)) return false
  saving.value = true
  if (!options.quiet) error.value = ''
  try {
    ensureHomeCentreSelected()
    const body = buildBody()
    let payload
    if (!detail.value?.id) {
      payload = await api.createExamination(collegeId.value, body)
      isNewExam.value = false
      await load({ resetPage: true })
    } else {
      payload = await api.updateExamination(collegeId.value, detail.value.id, body)
    }
    detail.value = payload.data
    selected.value = payload.data
    selectedCentreIds.value = (detail.value.assigned_centres || [])
      .map((c) => c.id)
      .filter(Boolean)
    ensureHomeCentreSelected()
    await loadRosterCount(detail.value.id)
    syncExamLocation({ replace: true })
    return true
  } catch (e) {
    error.value = e.message
    return false
  } finally {
    saving.value = false
  }
}

async function loadBankQuestions(options = { resetPage: false }) {
  if (!poolForm.value.bank_id) {
    bankQuestions.value = []
    bankQuestionMeta.value = { current_page: 1, last_page: 1, total: 0 }
    return
  }
  if (options.resetPage) bankQuestionPage.value = 1
  try {
    const payload = await api.questions(collegeId.value, {
      bank_id: poolForm.value.bank_id,
      status: 'approved',
      q: bankQuestionQ.value || undefined,
      per_page: 50,
      page: bankQuestionPage.value,
    })
    bankQuestions.value = payload.data || []
    bankQuestionMeta.value = payload.meta || bankQuestionMeta.value
    bankQuestionPage.value = bankQuestionMeta.value.current_page || bankQuestionPage.value
  } catch (e) {
    error.value = e.message
  }
}

function goBankQuestionPage(next) {
  const target = Number(next)
  if (!Number.isFinite(target) || target < 1 || target > bankQuestionMeta.value.last_page) return
  if (target === bankQuestionPage.value) return
  bankQuestionPage.value = target
  loadBankQuestions()
}

function togglePick(id) {
  if (pickIds.value.includes(id)) {
    pickIds.value = pickIds.value.filter((x) => x !== id)
  } else {
    pickIds.value = [...pickIds.value, id]
  }
}

async function addPickedQuestions() {
  if (!detail.value || !pickIds.value.length) return
  saving.value = true
  error.value = ''
  try {
    const sectionId = detail.value.sections?.[0]?.id
    const payload = await api.addExaminationItems(collegeId.value, detail.value.id, {
      items: pickIds.value.map((question_id) => ({ question_id, section_id: sectionId })),
    })
    detail.value = payload.data
    pickIds.value = []
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function removeItem(item) {
  if (!detail.value) return
  saving.value = true
  error.value = ''
  try {
    const payload = await api.removeExaminationItem(collegeId.value, detail.value.id, item.id)
    detail.value = payload.data
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function addPool() {
  if (!detail.value) return
  saving.value = true
  error.value = ''
  try {
    const payload = await api.addExaminationPool(collegeId.value, detail.value.id, {
      section_id: detail.value.sections?.[0]?.id,
      bank_id: poolForm.value.bank_id || null,
      topic_id: poolForm.value.topic_id || null,
      difficulty: poolForm.value.difficulty || null,
      pick_count: Number(poolForm.value.pick_count) || 1,
      marks_each: Number(poolForm.value.marks_each) || 1,
      title: poolForm.value.title || null,
    })
    detail.value = payload.data
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function removePool(pool) {
  if (!detail.value) return
  saving.value = true
  error.value = ''
  try {
    const payload = await api.removeExaminationPool(collegeId.value, detail.value.id, pool.id)
    detail.value = payload.data
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

async function ensureWorkflowMode() {
  if (!collegeId.value) return workflowMode.value
  try {
    const payload = await api.examinationWorkflow(collegeId.value)
    workflowMode.value = payload?.data?.mode || workflowMode.value || 'approval'
  } catch {
    // keep last known mode
  }
  return workflowMode.value
}

async function finishExam() {
  if (!detail.value) return
  saving.value = true
  error.value = ''
  try {
    const mode = await ensureWorkflowMode()
    if (mode === 'direct') {
      const payload = await api.publishExamination(collegeId.value, detail.value.id, {
        direct: true,
      })
      detail.value = payload.data.examination
      await load()
      backToList()
      return
    }
    const payload = await api.submitExamination(collegeId.value, detail.value.id)
    detail.value = payload.data?.examination || payload.data
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function statusTone(status) {
  if (status === 'published' || status === 'approved') return 'pill-ok'
  if (status === 'submitted' || status === 'in_review') return 'pill-azure'
  if (status === 'archived') return 'pill-slate'
  return 'pill-warn'
}

function stripHtml(html) {
  return String(html || '')
    .replace(/<[^>]+>/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()
}

const isEditable = computed(() => {
  if (isNewExam.value && !detail.value) return true
  return ['draft', 'returned'].includes(detail.value?.status)
})

const columns = [
  {
    key: 'examination',
    label: 'Examination',
    exportValue: (row) => row.title,
    class: 'row-pin',
    headerClass: 'row-pin',
  },
  {
    key: 'purpose',
    label: 'Purpose',
    value: (row) => purposeLabel(row.purpose),
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell text-[12px] text-muted',
  },
  {
    key: 'duration_minutes',
    label: 'Duration',
    value: (row) => `${row.duration_minutes} min`,
    exportValue: (row) => row.duration_minutes,
    class: 'text-[12px] text-muted',
  },
  {
    key: 'centre_pull',
    label: 'Pulls',
    exportValue: (row) => centrePullLabel(row),
    headerClass: 'hidden md:table-cell',
    class: 'hidden md:table-cell',
  },
  {
    key: 'centre_results',
    label: 'Pushes',
    exportValue: (row) => centreResultsLabel(row),
    headerClass: 'hidden lg:table-cell',
    class: 'hidden lg:table-cell',
  },
  { key: 'status', label: 'Status', value: (row) => row.status },
]

function centrePullLabel(row) {
  const status = row?.centre_pull?.status
  const pulls = Number(row?.centre_pull?.pulls || 0)
  const centres = Number(row?.centre_pull?.acked_centres || 0)
  if (status === 'pulled' || pulls > 0) {
    const pullBit = pulls === 1 ? '1 pull' : `${pulls} pulls`
    if (centres > 1) return `${pullBit} · ${centres} centres`
    return pullBit
  }
  if (status === 'not_pulled') return '0 pulls'
  if (status === 'awaiting_package') return 'Awaiting package'
  return '—'
}

function centrePullTone(row) {
  const status = row?.centre_pull?.status
  const pulls = Number(row?.centre_pull?.pulls || 0)
  if (status === 'pulled' || pulls > 0) return 'pill-ok'
  if (status === 'not_pulled') return 'pill-warn'
  if (status === 'awaiting_package') return 'pill-azure'
  return 'pill-slate'
}

function centrePullTitle(row) {
  const pulls = Number(row?.centre_pull?.pulls || 0)
  const centres = Number(row?.centre_pull?.acked_centres || 0)
  if (!pulls) return 'Centre has not pulled this exam package yet'
  return `${pulls} pull${pulls === 1 ? '' : 's'} across ${centres || 1} centre${centres === 1 ? '' : 's'}`
}

function centreResultsLabel(row) {
  const pushes = Number(row?.centre_results?.pushes ?? row?.centre_results?.events ?? 0)
  if (pushes > 0) return pushes === 1 ? '1 push' : `${pushes} pushes`
  return '0 pushes'
}

function centreResultsTone(row) {
  const pushes = Number(row?.centre_results?.pushes ?? row?.centre_results?.events ?? 0)
  return pushes > 0 ? 'pill-ok' : 'pill-slate'
}

function centreResultsTitle(row) {
  const byType = row?.centre_results?.by_type
  if (!byType || !Object.keys(byType).length) return 'No candidate results/attendance pushed from centres yet'
  return Object.entries(byType)
    .map(([type, count]) => `${type}: ${count}`)
    .join(' · ')
}

const registrationColumns = [
  {
    key: 'candidate',
    label: 'Candidate',
    exportValue: (row) => {
      const c = row.candidate || {}
      return `${c.candidate_number || '—'} · ${c.first_name || ''} ${c.last_name || ''}`.trim()
    },
    class: 'row-pin',
    headerClass: 'row-pin',
  },
  {
    key: 'candidate_type',
    label: 'Type',
    value: (row) => row.candidate?.candidate_type || '—',
    headerClass: 'hidden sm:table-cell',
    class: 'hidden sm:table-cell text-[12px] capitalize text-muted',
  },
  {
    key: 'status',
    label: 'Status',
    value: (row) => registrationStatusLabel(row.status),
  },
]

const registrationPageHint = computed(() => {
  const total = registeredRows.value.length
  if (!total) return '0'
  return `${total}`
})
</script>

<template>
  <div>
    <!-- LIST -->
    <template v-if="screen === 'list'">
      <PageHeader
        title="Exams"
        :description="isDirectWorkflow
          ? 'Create and open an exam to configure it, map candidates, then publish. Drafts stay editable.'
          : 'Create and open an exam to configure it, map candidates, then submit for review. Drafts stay editable.'"
        :icon="CalendarDays"
      >
        <template #actions>
          <button type="button" class="btn btn-secondary" @click="load()">
            <RefreshCw :size="14" /> Refresh
          </button>
          <button type="button" class="btn btn-primary" :disabled="!collegeId" @click="openCreate">
            <Plus :size="14" /> Create exam
          </button>
        </template>
      </PageHeader>

      <p v-if="error" class="module-error">{{ error }}</p>

      <DataTable
        title="Exams"
        :hint="pageHint"
        filename="examinations"
        :columns="columns"
        :rows="exams"
        :loading="loading"
        :q="filters.q"
        :filters="filters"
        :selects="filterSelects"
        search-placeholder="Search title"
        empty-title="No examinations yet"
        empty-description="Create an exam, then open it to configure settings, questions, venue, and candidate mapping."
        :server-meta="meta"
        @search="setFilter('q', $event)"
        @filter="setFilter"
        @page-change="goToPage"
        @per-page-change="changePerPage"
        @row-click="openDetail"
      >
        <template #cell-examination="{ row }">
          <div class="flex items-center gap-2.5">
            <RowActions :menu-id="row.id" :label="row.title" :items="examActions(row)" />
            <span class="min-w-0 text-[12.5px] font-semibold text-ink">{{ row.title }}</span>
          </div>
        </template>
        <template #cell-purpose="{ row }">
          <span class="status-pill pill-slate">{{ purposeLabel(row.purpose) }}</span>
        </template>
        <template #cell-centre_pull="{ row }">
          <span class="status-pill" :class="centrePullTone(row)" :title="centrePullTitle(row)">
            {{ centrePullLabel(row) }}
          </span>
        </template>
        <template #cell-centre_results="{ row }">
          <span class="status-pill" :class="centreResultsTone(row)" :title="centreResultsTitle(row)">
            {{ centreResultsLabel(row) }}
          </span>
        </template>
        <template #cell-status="{ row }">
          <span class="status-pill" :class="statusTone(row.status)">{{ row.status }}</span>
        </template>
      </DataTable>
    </template>

    <!-- CONFIGURE — section hub (tabs), not a linear wizard -->
    <template v-else-if="screen === 'configure' && (detail || isNewExam)">
      <div class="cbt-wizard cbt-exam-hub">
      <PageHeader
        :title="wizardTitle"
        description="Open any section below — work in any order. Status shows what’s done."
        :icon="CalendarDays"
      >
        <template #actions>
          <button type="button" class="btn btn-secondary" @click="backToList">
            <ArrowLeft :size="14" /> Back to exams
          </button>
          <button
            type="button"
            class="btn btn-secondary"
            :disabled="!detail"
            @click="openPreview(detail)"
          >
            <Eye :size="14" /> Preview
          </button>
          <button
            v-if="detail && isEditable"
            type="button"
            class="btn btn-primary"
            :disabled="saving || detail.validation?.ok === false"
            @click="finishExam"
          >
            <Send :size="14" />
            {{ finishActionLabel }}
          </button>
          <button
            v-else-if="detail?.status === 'published'"
            type="button"
            class="btn btn-danger"
            :disabled="saving"
            @click="askUnpublish(detail)"
          >
            <Undo2 :size="14" /> Unpublish
          </button>
          <button
            type="button"
            class="btn btn-danger"
            :disabled="!detail"
            @click="askDelete(detail)"
          >
            <Trash2 :size="14" /> Delete
          </button>
        </template>
      </PageHeader>

      <p v-if="error" class="module-error">{{ error }}</p>
      <p v-if="notice" class="module-notice">{{ notice }}</p>

      <div class="cbt-wizard__meta">
        <span class="status-pill" :class="setupStatus.className">{{ setupStatus.label }}</span>
        <span class="status-pill pill-slate">{{ purposeLabel(form.purpose) }}</span>
        <span>{{ detail?.total_marks ?? 0 }} marks · {{ form.duration_minutes || detail?.duration_minutes || 0 }} min</span>
        <span class="text-muted">{{ wizardProgress }}% required ready</span>
        <span
          v-if="detail?.validation"
          :class="detail.validation.ok ? 'text-ok' : 'text-danger'"
        >
          {{ detail.validation.ok ? finishReadyLabel : (detail.validation.errors?.[0] || 'Incomplete') }}
        </span>
      </div>

      <nav class="exam-section-tabs" aria-label="Examination sections">
        <button
          v-for="step in CONFIGURE_STEPS"
          :key="step.id"
          type="button"
          class="exam-section-tab"
          :class="{
            'is-active': configureStep === step.id,
            [`is-${configureStepState(step.id)}`]: true,
          }"
          :disabled="sectionTabDisabled(step.id)"
          :aria-current="configureStep === step.id ? 'page' : undefined"
          :title="sectionTabDisabled(step.id) ? 'Save Configuration first' : step.hint"
          @click="goConfigureStep(step.id)"
        >
          <Check v-if="configureStepComplete(step.id)" :size="13" stroke-width="2.5" />
          <component :is="step.icon" v-else :size="13" stroke-width="2.2" />
          <span class="exam-section-tab__title">{{ step.title }}</span>
          <span class="exam-section-tab__status" :class="sectionStatus(step.id).tone">
            {{ sectionStatus(step.id).label }}
          </span>
        </button>
      </nav>

      <div class="cbt-wizard__layout">
        <section class="cbt-wizard__main" :key="configureStep">
          <header class="cbt-wizard__panel-head">
            <div class="cbt-wizard__panel-heading">
              <span class="cbt-wizard__panel-icon">
                <component :is="configureStepMeta.icon" :size="18" stroke-width="2.2" />
              </span>
              <div>
                <h2 class="cbt-wizard__panel-title">{{ configureStepMeta.title }}</h2>
                <p class="cbt-wizard__panel-hint">{{ configureStepMeta.hint }}</p>
              </div>
            </div>
            <span class="status-pill" :class="sectionStatus(configureStep).tone">
              {{ sectionStatus(configureStep).label }}
            </span>
          </header>

          <div class="cbt-wizard__panel-body">
          <!-- Step: Settings -->
          <div v-show="configureStep === 'settings'" class="cbt-wizard__form">
            <div class="cbt-wizard__fields cbt-wizard__fields--settings">
              <label>
                Purpose
                <select
                  v-select2
                  v-model="form.purpose"
                  class="control"
                  :disabled="!isEditable"
                  @change="onPurposeChange"
                >
                  <option v-for="p in PURPOSE_OPTIONS" :key="p.value" :value="p.value">{{ p.label }}</option>
                </select>
              </label>
              <label class="cbt-wizard__title-field">
                Title
                <input v-model="form.title" class="control" :disabled="!isEditable" placeholder="Examination title" />
              </label>
              <label :class="{ 'cbt-wizard__span-2': !isAcademicPurpose }">
                Course
                <select
                  v-select2
                  v-model="form.course_id"
                  class="control"
                  :disabled="!isEditable"
                  @change="onCourseChange"
                >
                  <option value="">—</option>
                  <option v-for="c in academic.courses" :key="c.id" :value="c.id">{{ c.code }} · {{ c.name }}</option>
                </select>
              </label>
              <label v-if="isAcademicPurpose">
                Session
                <select v-select2 v-model="form.session_id" class="control" :disabled="!isEditable">
                  <option value="">—</option>
                  <option v-for="s in academic.sessions" :key="s.id" :value="s.id">{{ s.code }}</option>
                </select>
              </label>
              <label v-if="isAcademicPurpose">
                Semester
                <select v-select2 v-model="form.semester_id" class="control" :disabled="!isEditable">
                  <option value="">—</option>
                  <option v-for="s in academic.semesters" :key="s.id" :value="s.id">{{ s.name }}</option>
                </select>
              </label>
              <div class="cbt-wizard__schedule-row cbt-wizard__span-2">
                <label>
                  Starts
                  <DateTimePicker
                    v-model="form.starts_at"
                    :disabled="!isEditable"
                    required
                    placeholder="Select start date & time"
                  />
                </label>
                <label>
                  Ends
                  <DateTimePicker
                    v-model="form.ends_at"
                    :disabled="!isEditable"
                    placeholder="Select end date & time"
                  />
                </label>
                <label>
                  Duration (minutes)
                  <input v-model.number="form.duration_minutes" type="number" min="1" class="control" :disabled="!isEditable" placeholder="Minutes" />
                </label>
              </div>
              <p class="cbt-wizard__span-2 text-[12px] text-muted -mt-1 mb-0">
                Centres can download this paper only on the start date. After the end time, downloads stop.
              </p>
              <label>
                Attempts
                <input v-model.number="form.attempt_limit" type="number" min="1" class="control" :disabled="!isEditable" placeholder="e.g. 1" />
              </label>
              <div class="cbt-wizard__shuffle-field">
                <span class="cbt-wizard__shuffle-label">Shuffle</span>
                <div class="cbt-wizard__choices">
                  <label class="choice">
                    <input v-model="form.shuffle_questions" type="checkbox" :disabled="!isEditable" />
                    <span>Questions</span>
                  </label>
                  <label class="choice">
                    <input v-model="form.shuffle_options" type="checkbox" :disabled="!isEditable" />
                    <span>Options</span>
                  </label>
                </div>
              </div>
              <label class="cbt-wizard__span-2">
                Instructions
                <textarea v-model="form.instructions" class="control" rows="3" :disabled="!isEditable" placeholder="Instructions shown to candidates before the exam…" />
              </label>
            </div>
            <div v-if="isEditable" class="mt-2 mb-3 flex flex-wrap gap-2">
              <button type="button" class="btn btn-primary" :disabled="saving" @click="saveCurrentSection">
                {{ saving ? 'Saving…' : (detail ? 'Save configuration' : 'Create draft') }}
              </button>
            </div>
            <div v-else-if="detail?.status === 'published'" class="mt-5 mb-1 flex flex-wrap gap-2">
              <button
                type="button"
                class="btn btn-danger"
                :disabled="saving"
                @click="askUnpublish(detail)"
              >
                <Undo2 :size="14" /> Unpublish
              </button>
            </div>
          </div>

          <!-- Step: Centre -->
          <div v-show="configureStep === 'centres'" class="cbt-wizard__form space-y-3">
            <div class="cbt-wizard__full">
              <p class="text-[12px] font-medium text-ink">Exam Venue</p>
              <div
                v-if="homeCentre || selectedCentreLabels.length"
                class="mt-1 rounded-panel border border-line bg-canvas/50 px-3 py-2 text-[13px] text-ink"
              >
                <template v-if="homeCentre">
                  <span class="font-mono font-semibold">{{ homeCentre.code }}</span>
                  <span class="text-muted"> · {{ homeCentre.name }}</span>
                </template>
                <template v-else>
                  {{ selectedCentreLabels.join('; ') }}
                </template>
              </div>
              <p v-else class="mt-1 text-[12px] text-danger">
                No exam venue for this college yet. Ask the platform admin to provision one.
              </p>
            </div>
            <div v-if="isEditable && detail" class="flex flex-wrap gap-2">
              <button type="button" class="btn btn-primary" :disabled="saving" @click="saveCurrentSection">
                {{ saving ? 'Saving…' : 'Save venue' }}
              </button>
            </div>
          </div>

          <!-- Step: Questions -->
          <div v-show="configureStep === 'questions'" class="space-y-4">
            <p v-if="!detail" class="text-[13px] text-muted">
              Save Configuration first to create this draft, then add questions.
            </p>
            <div v-else-if="isEditable" class="space-y-3 rounded-panel border border-line p-3">
              <p class="text-[12px] font-semibold text-ink">Add approved questions</p>
              <div class="grid gap-2 sm:grid-cols-[1fr_auto]">
                <select v-select2 v-model="poolForm.bank_id" class="control" @change="loadBankQuestions({ resetPage: true })">
                  <option value="">Select bank…</option>
                  <option v-for="b in banks" :key="b.id" :value="b.id">{{ b.name }}</option>
                </select>
                <button type="button" class="btn btn-secondary" @click="loadBankQuestions({ resetPage: true })">Load</button>
              </div>
              <div v-if="poolForm.bank_id" class="grid gap-2 sm:grid-cols-[1fr_auto]">
                <input
                  v-model="bankQuestionQ"
                  type="search"
                  class="control"
                  placeholder="Search questions in bank…"
                  @keydown.enter.prevent="loadBankQuestions({ resetPage: true })"
                />
                <button type="button" class="btn btn-secondary" @click="loadBankQuestions({ resetPage: true })">Search</button>
              </div>
              <div v-if="bankQuestions.length" class="max-h-56 space-y-1 overflow-y-auto">
                <label
                  v-for="q in bankQuestions"
                  :key="q.id"
                  class="choice w-full"
                >
                  <input type="checkbox" :checked="pickIds.includes(q.id)" @change="togglePick(q.id)" />
                  <span class="min-w-0 text-[12px] text-ink">
                    <b class="capitalize">{{ q.type.replaceAll('_', ' ') }}</b>
                    · {{ stripHtml(q.stem).slice(0, 90) }}
                  </span>
                </label>
              </div>
              <div
                v-if="bankQuestionMeta.total > 0"
                class="flex flex-wrap items-center justify-between gap-2 text-[12px] text-muted"
              >
                <span>Page {{ bankQuestionMeta.current_page }} of {{ bankQuestionMeta.last_page }} ({{ bankQuestionMeta.total }} questions)</span>
                <span class="flex gap-1">
                  <button
                    type="button"
                    class="btn btn-sm btn-secondary"
                    :disabled="bankQuestionMeta.current_page <= 1"
                    @click="goBankQuestionPage(bankQuestionMeta.current_page - 1)"
                  >
                    <ChevronLeft :size="14" />
                  </button>
                  <button
                    type="button"
                    class="btn btn-sm btn-secondary"
                    :disabled="bankQuestionMeta.current_page >= bankQuestionMeta.last_page"
                    @click="goBankQuestionPage(bankQuestionMeta.current_page + 1)"
                  >
                    <ChevronRight :size="14" />
                  </button>
                </span>
              </div>
              <button type="button" class="btn btn-primary" :disabled="!pickIds.length || saving" @click="addPickedQuestions">
                Add selected ({{ pickIds.length }})
              </button>
            </div>

            <div v-if="detail">
              <p class="mb-2 text-[12px] font-semibold text-ink">Fixed questions · {{ sectionItems.length }}</p>
              <ul class="space-y-1">
                <li
                  v-for="item in sectionItems"
                  :key="item.id"
                  class="flex items-start justify-between gap-2 rounded-panel border border-line px-3 py-2"
                >
                  <span class="min-w-0 text-[12px] text-ink">
                    {{ stripHtml(item.question?.stem).slice(0, 110) }}
                    <small class="mt-0.5 block text-muted">{{ item.marks }} marks · {{ item.section_title }}</small>
                  </span>
                  <button
                    v-if="isEditable"
                    type="button"
                    class="icon-btn text-danger"
                    aria-label="Remove"
                    @click="removeItem(item)"
                  >
                    <Trash2 :size="14" />
                  </button>
                </li>
                <li v-if="!sectionItems.length" class="text-[12px] text-muted">No fixed questions yet.</li>
              </ul>
            </div>
          </div>

          <!-- Step: Pools -->
          <div v-show="configureStep === 'pools'" class="space-y-4">
            <p v-if="!detail" class="text-[13px] text-muted">
              Save Configuration first. Pools are optional — skip if you only use fixed questions.
            </p>
            <div v-else-if="isEditable" class="space-y-2 rounded-panel border border-line p-3">
              <p class="text-[12px] font-semibold text-ink">Add random pool <span class="font-normal text-muted">(optional)</span></p>
              <div class="grid gap-2 sm:grid-cols-2">
                <select v-select2 v-model="poolForm.bank_id" class="control">
                  <option v-for="b in banks" :key="b.id" :value="b.id">{{ b.name }}</option>
                </select>
                <select v-select2 v-model="poolForm.topic_id" class="control">
                  <option value="">Any topic</option>
                  <option v-for="t in topics" :key="t.id" :value="t.id">{{ t.name }}</option>
                </select>
                <select v-select2 v-model="poolForm.difficulty" class="control">
                  <option value="">Any difficulty</option>
                  <option value="easy">Easy</option>
                  <option value="medium">Medium</option>
                  <option value="hard">Hard</option>
                </select>
                <input v-model.number="poolForm.pick_count" type="number" min="1" class="control" placeholder="Pick count" />
                <input v-model.number="poolForm.marks_each" type="number" min="0" step="0.5" class="control" placeholder="Marks each" />
                <input v-model="poolForm.title" class="control" placeholder="Pool title" />
              </div>
              <button type="button" class="btn btn-secondary" :disabled="saving" @click="addPool">Add pool</button>
            </div>

            <div v-if="detail">
              <p class="mb-2 text-[12px] font-semibold text-ink">Pools · {{ allPools.length }}</p>
              <ul class="space-y-1">
                <li
                  v-for="pool in allPools"
                  :key="pool.id"
                  class="flex items-center justify-between gap-2 rounded-panel border border-line px-3 py-2 text-[12px]"
                >
                  <span>
                    {{ pool.title || 'Pool' }} · pick {{ pool.pick_count }} × {{ pool.marks_each }} marks
                    <small class="mt-0.5 block text-muted">{{ pool.bank?.name || 'Any bank' }} · {{ pool.difficulty || 'any' }}</small>
                  </span>
                  <button v-if="isEditable" type="button" class="icon-btn text-danger" @click="removePool(pool)">
                    <Trash2 :size="14" />
                  </button>
                </li>
                <li v-if="!allPools.length" class="text-[12px] text-muted">No pools yet.</li>
              </ul>
            </div>
          </div>

          <!-- Step: Candidates (optional) — exam roster, not the college Candidates directory -->
          <div v-show="configureStep === 'candidates'" class="cbt-exam-roster">
            <p v-if="!detail" class="text-[13px] text-muted px-1">
              Save Configuration first. You can import candidates anytime before or after publish.
            </p>
            <DataTable
              v-else
              title="Registered candidates"
              :hint="registrationPageHint"
              filename="exam-candidates"
              :columns="registrationColumns"
              :rows="registeredRows"
              search-placeholder="Search number or name"
              empty-title="No candidates registered"
              empty-description="Import registration numbers to map existing people to this exam."
              :paginate="true"
              :page-size="15"
            >
              <template #actions>
                <button type="button" class="btn btn-secondary" :disabled="saving" @click="loadRosterCount(detail.id)">
                  <RefreshCw :size="14" /> Refresh
                </button>
                <button type="button" class="btn btn-primary" :disabled="saving" @click="openRegisterModal">
                  <UserPlus :size="14" /> Import candidates
                </button>
              </template>
              <template #cell-candidate="{ row }">
                <div class="flex items-center gap-2.5">
                  <RowActions
                    :menu-id="`reg-${row.id}`"
                    :label="row.candidate?.candidate_number || row.id"
                    :items="registrationActions(row)"
                  />
                  <span class="min-w-0">
                    <span class="block font-mono text-[12.5px] font-semibold text-ink">
                      {{ row.candidate?.candidate_number || '—' }}
                    </span>
                    <span class="mt-0.5 block text-[12px] text-muted">
                      {{ row.candidate?.first_name }} {{ row.candidate?.last_name }}
                    </span>
                  </span>
                </div>
              </template>
              <template #cell-status="{ row }">
                <span
                  class="status-pill"
                  :class="{
                    'pill-ok': row.status === 'registered',
                    'pill-warn': row.status === 'blocked',
                    'pill-slate': row.status === 'dropped' || row.status === 'completed',
                  }"
                >
                  {{ registrationStatusLabel(row.status) }}
                </span>
              </template>
            </DataTable>
          </div>

          <!-- Step: Review -->
          <div v-show="configureStep === 'review'" class="cbt-wizard__form space-y-4">
            <dl class="cbt-wizard__summary">
              <div>
                <dt>Purpose</dt>
                <dd>{{ purposeLabel(form.purpose) }}</dd>
              </div>
              <div>
                <dt>Course</dt>
                <dd>{{ selectedCourseLabel }}</dd>
              </div>
              <div v-if="isAcademicPurpose">
                <dt>Session / semester</dt>
                <dd>
                  {{ academic.sessions.find((s) => s.id === form.session_id)?.code || '—' }}
                  ·
                  {{ academic.semesters.find((s) => s.id === form.semester_id)?.name || '—' }}
                </dd>
              </div>
              <div>
                <dt>Schedule</dt>
                <dd>
                  {{ formatSchedule(form.starts_at || detail?.starts_at) }}
                  <template v-if="form.ends_at || detail?.ends_at">
                    → {{ formatSchedule(form.ends_at || detail?.ends_at) }}
                  </template>
                </dd>
              </div>
              <div>
                <dt>Duration</dt>
                <dd>{{ form.duration_minutes }} minutes · {{ detail?.total_marks ?? 0 }} marks</dd>
              </div>
              <div>
                <dt>Venue</dt>
                <dd>
                  <template v-if="selectedCentreLabels.length">
                    {{ selectedCentreLabels.join('; ') }}
                  </template>
                  <template v-else-if="homeCentre">
                    {{ homeCentre.code }} · {{ homeCentre.name }}
                  </template>
                  <span v-else class="text-muted">None assigned</span>
                </dd>
              </div>
              <div>
                <dt>Content</dt>
                <dd>{{ sectionItems.length }} fixed · {{ allPools.length }} pools</dd>
              </div>
              <div>
                <dt>Candidates</dt>
                <dd>{{ rosterCount }} registered</dd>
              </div>
            </dl>
            <p v-if="!detail" class="text-[13px] text-muted">
              Save Configuration to create this draft before finishing.
            </p>
            <div
              v-else-if="detail.validation"
              class="cbt-wizard__validation"
              :class="detail.validation.ok ? 'is-ok' : 'is-bad'"
            >
              <template v-if="detail.validation.ok">
                {{ finishReadyLabel }}
              </template>
              <ul v-else class="cbt-wizard__validation-list">
                <li v-for="(msg, i) in (detail.validation.errors || [])" :key="`val-${i}`">{{ msg }}</li>
              </ul>
            </div>
            <div v-if="detail" class="cbt-wizard__inline-actions">
              <button type="button" class="btn btn-secondary" @click="openPreview(detail)">
                <Eye :size="14" /> Preview paper
              </button>
              <button
                v-if="isEditable"
                type="button"
                class="btn btn-primary"
                :disabled="saving || detail.validation?.ok === false"
                @click="finishExam"
              >
                <Send :size="14" />
                {{ finishActionLabel }}
              </button>
              <button
                v-else-if="detail.status === 'published'"
                type="button"
                class="btn btn-danger"
                :disabled="saving"
                @click="askUnpublish(detail)"
              >
                <Undo2 :size="14" /> Unpublish
              </button>
            </div>
          </div>
          </div>

          <footer
            v-if="configureStep === 'review' && isEditable && detail"
            class="cbt-wizard__footer"
          >
            <button
              type="button"
              class="btn btn-primary"
              :disabled="saving || detail.validation?.ok === false"
              @click="finishExam"
            >
              <Send :size="14" />
              {{ finishActionLabel }}
            </button>
          </footer>
        </section>
      </div>
      </div>
    </template>

    <!-- PREVIEW -->
    <template v-else-if="screen === 'preview'">
      <PageHeader
        title="Candidate preview"
        description="How the paper looks with answer keys hidden."
        :icon="Eye"
      >
        <template #actions>
          <button type="button" class="btn btn-secondary" @click="backFromPreview">
            <ArrowLeft :size="14" /> Back
          </button>
        </template>
      </PageHeader>

      <p v-if="error" class="module-error">{{ error }}</p>

      <PanelCard v-if="preview" title="Preview" body-class="p-4 sm:p-5">
        <div class="space-y-4">
          <p class="text-[13px] text-muted">{{ preview.preview_note }}</p>
          <div v-for="section in preview.sections" :key="section.id" class="space-y-3">
            <h3 class="text-[14px] font-bold text-ink">{{ section.title }}</h3>
            <article
              v-for="(item, index) in section.items"
              :key="item.id"
              class="rounded-panel border border-line p-3"
            >
              <p class="text-[11px] font-semibold uppercase tracking-wide text-faint">
                Q{{ index + 1 }} · {{ item.marks }} marks
              </p>
              <div class="mt-2 text-[13px] text-ink" v-html="item.question?.stem" />
              <ul v-if="item.question?.options?.length" class="mt-2 space-y-1">
                <li
                  v-for="opt in item.question.options"
                  :key="opt.id"
                  class="rounded-[8px] border border-line px-2.5 py-1.5 text-[12px] text-muted"
                >
                  <b class="text-ink">{{ opt.label }}.</b> {{ opt.content }}
                </li>
              </ul>
            </article>
          </div>
        </div>
      </PanelCard>
    </template>

    <AppModal
      :open="modal === 'register'"
      title="Import candidates"
      subtitle="Paste registration numbers. Matching people are registered for this exam."
      size="md"
      @close="modal = null"
    >
      <ImportExamCandidatesForm
        form-id="exam-registration-form"
        :form="registerForm"
        :examination-title="detail?.title || ''"
        @submit="saveExamRegistrations"
      />
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="modal = null">Cancel</button>
        <button
          type="submit"
          form="exam-registration-form"
          class="btn btn-primary"
          :disabled="saving || !importParsedCount"
        >
          {{ saving ? 'Importing…' : (importParsedCount ? `Import ${importParsedCount}` : 'Import') }}
        </button>
      </template>
    </AppModal>

    <AppModal
      :open="modal === 'package'"
      title="Package details"
      size="lg"
      @close="modal = null; packageDetail = null"
    >
      <div v-if="packageDetail" class="space-y-3 text-[12px]">
        <p><b>Title</b> · {{ packageDetail.title }}</p>
        <p><b>Version</b> · {{ packageDetail.version }}</p>
        <p><b>Status</b> · {{ packageDetail.status }}</p>
        <p><b>SHA-256</b> · <span class="font-mono break-all">{{ packageDetail.content_sha256 }}</span></p>
        <p><b>Signature</b> · {{ packageDetail.signature?.algorithm }} · {{ packageDetail.signature?.key_id }}</p>
        <p><b>Candidate-safe</b> · {{ packageDetail.candidate_safe ? 'yes' : 'no' }}</p>
        <div v-if="packageDetail.assigned_centres?.length" class="rounded-panel border border-line p-3">
          <p class="mb-2 font-semibold text-ink">Assigned centres</p>
          <ul class="space-y-1">
            <li v-for="c in packageDetail.assigned_centres" :key="c.id || c.code" class="text-muted">
              <b class="font-mono text-ink">{{ c.code }}</b> · {{ c.name }}
            </li>
          </ul>
        </div>
        <pre class="max-h-64 overflow-auto rounded-panel border border-line bg-canvas/50 p-3 font-mono text-[11px]">{{ JSON.stringify(packageDetail.manifest, null, 2) }}</pre>
      </div>
      <template #footer>
        <button type="button" class="btn btn-secondary" @click="modal = null; packageDetail = null">Close</button>
        <button
          v-if="packageDetail?.status === 'ready'"
          type="button"
          class="btn btn-primary"
          :disabled="saving"
          @click="pendingDistribute = packageDetail; modal = 'confirm-distribute'"
        >
          <CloudUpload :size="14" /> Mark distributed
        </button>
      </template>
    </AppModal>

    <AppModal
      :open="modal === 'confirm-distribute'"
      title="Mark package distributed?"
      @close="modal = null; pendingDistribute = null"
    >
      <p class="modal-copy">
        Confirm that package
        <b>{{ pendingDistribute?.title || pendingDistribute?.examination?.title }}</b>
        has been delivered to centre runtimes. This records distribution on the package and can stop new centre pulls of this package.
      </p>
      <template #footer>
        <button
          type="button"
          class="btn btn-secondary"
          :disabled="saving"
          @click="modal = null; pendingDistribute = null"
        >
          Cancel
        </button>
        <button type="button" class="btn btn-primary" :disabled="saving" @click="distributeConfirmed">
          {{ saving ? 'Updating…' : 'Mark distributed' }}
        </button>
      </template>
    </AppModal>

    <AppModal
      :open="modal === 'unpublish'"
      title="Unpublish examination"
      size="sm"
      danger
      @close="closeUnpublishModal"
    >
      <p class="modal-copy">
        Unpublish <b>{{ unpublishTarget?.title }}</b>? The exam returns to draft, and its packages are withdrawn from the centre download feed. Centres that already pulled a copy keep what they have.
        <template v-if="(unpublishTarget?.centre_pull?.pulls || 0) > 0">
          <br /><br />
          This exam has already been pulled {{ unpublishTarget.centre_pull.pulls }} time(s).
        </template>
      </p>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="closeUnpublishModal">Cancel</button>
        <button type="button" class="btn btn-danger" :disabled="saving" @click="confirmUnpublish">
          {{ saving ? 'Unpublishing…' : 'Unpublish' }}
        </button>
      </template>
    </AppModal>

    <AppModal
      :open="modal === 'delete'"
      title="Delete examination"
      size="sm"
      danger
      @close="closeDeleteModal"
    >
      <p class="modal-copy">
        Delete <b>{{ deleteTarget?.title }}</b>
        <template v-if="deleteTarget"> · {{ deleteTarget.title }}</template>?
        Questions, pools, and packages for this draft will be removed. Distributed exams cannot be deleted.
      </p>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="closeDeleteModal">Cancel</button>
        <button type="button" class="btn btn-danger" :disabled="saving" @click="confirmDelete">
          {{ saving ? 'Deleting…' : 'Delete' }}
        </button>
      </template>
    </AppModal>
  </div>
</template>
