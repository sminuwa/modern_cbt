<script setup>
import { computed, onMounted, ref, watch } from 'vue'
import {
  ArrowLeft, Check, CheckCircle2, ChevronLeft, ChevronRight, ClipboardCheck, Download, Eye, FileText, History, ImagePlus,
  KeyRound, Layers3, Pencil, Plus, RefreshCw, SlidersHorizontal, Trash2, Upload,
} from 'lucide-vue-next'
import { api } from '../api'
import AppModal from './AppModal.vue'
import DataTable from './DataTable.vue'
import PageHeader from './PageHeader.vue'
import RowActions from './RowActions.vue'

const TYPE_OPTIONS = [
  { value: 'single_choice', label: 'Single choice' },
  { value: 'multiple_select', label: 'Multiple select' },
  { value: 'true_false', label: 'True / False' },
  { value: 'fill_blank', label: 'Fill in the blank' },
  { value: 'short_answer', label: 'Short answer' },
  { value: 'essay', label: 'Essay' },
  { value: 'matching', label: 'Matching' },
  { value: 'ordering', label: 'Ordering' },
  { value: 'image', label: 'Image-based' },
  { value: 'mathematical', label: 'Mathematical' },
]

const WIZARD_STEPS = [
  { id: 1, title: 'Basics', hint: 'Bank, type, marks', icon: SlidersHorizontal },
  { id: 2, title: 'Content', hint: 'Stem and images', icon: FileText },
  { id: 3, title: 'Answers', hint: 'Keys and scoring', icon: KeyRound },
  { id: 4, title: 'Review', hint: 'Preview and save', icon: ClipboardCheck },
]

const collegeId = ref(localStorage.getItem('cbt_college_id') || '')
const loading = ref(true)
const error = ref('')
const notice = ref('')
const saving = ref(false)
const questions = ref([])
const banks = ref([])
const topics = ref([])
const academic = ref({ courses: [] })
const filters = ref({ q: '', type: '', status: '', bank_id: '' })
const page = ref(1)
const perPage = ref(10)
const meta = ref({ current_page: 1, last_page: 1, per_page: 10, total: 0, from: null, to: null })
const mode = ref('list') // list | editor
const wizardStep = ref(1)
const modal = ref(null)
const form = ref(emptyForm())
const selected = ref(null)
const versions = ref([])
const importFile = ref(null)
const importBankId = ref('')
const catalogLoaded = ref(false)
const preview = ref(null)
const previewLoading = ref(false)

const pageHint = computed(() => {
  if (loading.value) return 'Loading…'
  if (!meta.value.total) return '0'
  return `${meta.value.from}–${meta.value.to} of ${meta.value.total}`
})

function emptyForm() {
  return {
    bank_id: '',
    course_id: '',
    topic_id: '',
    type: 'single_choice',
    stem: '',
    marks: 1,
    difficulty: 'medium',
    status: 'draft',
    explanation: '',
    tags: '',
    options: defaultOptions(),
    accepted_answers: [''],
    case_sensitive: false,
    essay_min_words: null,
    essay_max_words: null,
    essay_notes: '',
    match_pairs: [
      { left: '', right: '' },
      { left: '', right: '' },
    ],
    order_items: ['', '', ''],
    media: [], // { id?, url?, preview?, file?, alt?, keep? }
  }
}

function defaultOptions() {
  return [
    { label: 'A', content: '', is_correct: false },
    { label: 'B', content: '', is_correct: false },
    { label: 'C', content: '', is_correct: false },
    { label: 'D', content: '', is_correct: false },
  ]
}

const typeLabel = (type) => TYPE_OPTIONS.find((t) => t.value === type)?.label || type

const filterSelects = computed(() => [
  {
    key: 'bank_id',
    label: 'Bank',
    options: banks.value.map((b) => ({ value: b.id, label: b.name })),
  },
  {
    key: 'type',
    label: 'Type',
    options: TYPE_OPTIONS.map((t) => ({ value: t.value, label: t.label })),
  },
  {
    key: 'status',
    label: 'Status',
    options: [
      { value: 'draft', label: 'Draft' },
      { value: 'in_review', label: 'In review' },
      { value: 'approved', label: 'Approved' },
      { value: 'retired', label: 'Retired' },
    ],
  },
])

const needsOptions = computed(() =>
  ['single_choice', 'multiple_select', 'true_false', 'image', 'mathematical'].includes(form.value.type),
)
const isFillOrShort = computed(() => ['fill_blank', 'short_answer'].includes(form.value.type))
const isEssay = computed(() => form.value.type === 'essay')
const isMatching = computed(() => form.value.type === 'matching')
const isOrdering = computed(() => form.value.type === 'ordering')
const needsImages = computed(() => form.value.type === 'image' || form.value.media.length > 0)

watch(
  () => form.value.type,
  (type, prev) => {
    if (type === prev || mode.value !== 'editor') return
    onTypeChange()
  },
)

function questionActions(row) {
  return [
    { key: 'preview', label: 'Preview as candidate', icon: Eye, onSelect: () => openPreview(row) },
    { key: 'edit', label: 'Edit', icon: Pencil, onSelect: () => openEdit(row) },
    { key: 'review', label: 'Approve', icon: CheckCircle2, onSelect: () => review(row, 'approved') },
    { key: 'versions', label: 'Versions', icon: History, onSelect: () => openVersions(row) },
  ]
}

function typeNeedsOptions(type) {
  return ['single_choice', 'multiple_select', 'true_false', 'image', 'mathematical'].includes(type)
}

function shuffleCopy(items) {
  const arr = [...items]
  for (let i = arr.length - 1; i > 0; i -= 1) {
    const j = Math.floor(Math.random() * (i + 1))
    ;[arr[i], arr[j]] = [arr[j], arr[i]]
  }
  return arr
}

function buildCandidatePreview(q) {
  const answer = q.answer || {}
  const matchPairs = Array.isArray(answer.pairs) ? answer.pairs : []
  const lefts = matchPairs.map((p) => p.left).filter((v) => String(v || '').trim())
  const rights = matchPairs.map((p) => p.right).filter((v) => String(v || '').trim())
  const orderItems = Array.isArray(answer.order)
    ? answer.order.map(String).filter((v) => v.trim())
    : []

  return {
    id: q.id,
    type: q.type,
    stem: q.stem || '',
    marks: q.marks ?? 1,
    difficulty: q.difficulty || 'medium',
    media: (q.media || []).map((m) => ({
      id: m.id,
      url: m.url,
      alt: m.alt || '',
    })),
    options: (q.options || [])
      .map((o) => ({ label: o.label || '', content: o.content || '' }))
      .filter((o) => o.content.trim()),
    match_lefts: lefts,
    match_rights: shuffleCopy(rights),
    order_items: shuffleCopy(orderItems),
    essay_min_words: answer.min_words ?? null,
    essay_max_words: answer.max_words ?? null,
  }
}

async function openPreview(row) {
  error.value = ''
  preview.value = null
  previewLoading.value = true
  modal.value = 'preview'
  try {
    const payload = await api.question(collegeId.value, row.id)
    preview.value = buildCandidatePreview(payload.data || row)
  } catch (e) {
    error.value = e.message
    modal.value = null
  } finally {
    previewLoading.value = false
  }
}

function closePreview() {
  modal.value = null
  preview.value = null
  previewLoading.value = false
}

function editFromPreview() {
  const id = preview.value?.id
  closePreview()
  if (id) openEdit({ id })
}

async function loadCatalog() {
  const [bankPayload, academicPayload] = await Promise.all([
    api.questionBanks(collegeId.value, { options: 1 }),
    api.academic(collegeId.value, { options: 1 }),
  ])
  banks.value = bankPayload.data?.banks || []
  topics.value = bankPayload.data?.topics || []
  academic.value = academicPayload.data || academic.value
  catalogLoaded.value = true
}

async function load(options = { resetPage: false }) {
  collegeId.value = localStorage.getItem('cbt_college_id') || ''
  loading.value = true
  error.value = ''
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    questions.value = []
    loading.value = false
    return
  }
  if (options.resetPage) page.value = 1
  try {
    const requests = [
      api.questions(collegeId.value, {
        ...filters.value,
        page: page.value,
        per_page: perPage.value,
      }),
    ]
    if (!catalogLoaded.value) requests.push(loadCatalog())
    const [qPayload] = await Promise.all(requests)
    questions.value = qPayload.data || []
    meta.value = {
      current_page: qPayload.meta?.current_page ?? page.value,
      last_page: qPayload.meta?.last_page ?? 1,
      per_page: qPayload.meta?.per_page ?? perPage.value,
      total: qPayload.meta?.total ?? questions.value.length,
      from: qPayload.meta?.from ?? null,
      to: qPayload.meta?.to ?? null,
    }
    page.value = meta.value.current_page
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

function onTypeChange() {
  if (form.value.type === 'true_false') {
    form.value.options = [
      { label: 'T', content: 'True', is_correct: true },
      { label: 'F', content: 'False', is_correct: false },
    ]
  } else if (needsOptions.value && form.value.options.length < 2) {
    form.value.options = defaultOptions()
  }
  if (isFillOrShort.value && !form.value.accepted_answers.length) {
    form.value.accepted_answers = ['']
  }
  if (isMatching.value && form.value.match_pairs.length < 2) {
    form.value.match_pairs = [
      { left: '', right: '' },
      { left: '', right: '' },
    ]
  }
  if (isOrdering.value && form.value.order_items.length < 2) {
    form.value.order_items = ['', '', '']
  }
}

function addOption() {
  const next = String.fromCharCode(65 + form.value.options.length)
  form.value.options.push({ label: next, content: '', is_correct: false })
}

function setSingleCorrect(index) {
  if (form.value.type !== 'single_choice' && form.value.type !== 'true_false' && form.value.type !== 'image' && form.value.type !== 'mathematical') {
    return
  }
  form.value.options.forEach((o, i) => {
    o.is_correct = i === index
  })
}

function openCreate() {
  selected.value = null
  form.value = {
    ...emptyForm(),
    bank_id: banks.value[0]?.id || '',
    course_id: academic.value.courses[0]?.id || '',
    topic_id: topics.value[0]?.id || '',
  }
  wizardStep.value = 1
  mode.value = 'editor'
  error.value = ''
  notice.value = ''
}

async function openEdit(row) {
  error.value = ''
  notice.value = ''
  saving.value = true
  try {
    const payload = await api.question(collegeId.value, row.id)
    const q = payload.data || row
    selected.value = q
    const answer = q.answer || {}
    form.value = {
      bank_id: q.bank_id || '',
      course_id: q.course_id || '',
      topic_id: q.topic_id || '',
      type: q.type,
      stem: q.stem || '',
      marks: q.marks ?? 1,
      difficulty: q.difficulty || 'medium',
      status: q.status || 'draft',
      explanation: q.explanation || '',
      tags: (q.tags || []).map((t) => t.name).join(', '),
      options: (q.options || []).map((o) => ({
        label: o.label || '',
        content: o.content || '',
        is_correct: !!o.is_correct,
      })),
      accepted_answers: Array.isArray(answer.accepted)
        ? answer.accepted.map(String)
        : [''],
      case_sensitive: !!answer.case_sensitive,
      essay_min_words: answer.min_words ?? null,
      essay_max_words: answer.max_words ?? null,
      essay_notes: answer.notes || answer.rubric || '',
      match_pairs: Array.isArray(answer.pairs) && answer.pairs.length
        ? answer.pairs.map((p) => ({ left: p.left || '', right: p.right || '' }))
        : [
            { left: '', right: '' },
            { left: '', right: '' },
          ],
      order_items: Array.isArray(answer.order) && answer.order.length
        ? answer.order.map(String)
        : ['', '', ''],
      media: (q.media || []).map((m) => ({
        id: m.id,
        url: m.url,
        preview: m.url,
        alt: m.alt || '',
        keep: true,
      })),
    }
    if (!form.value.options.length && needsOptions.value) onTypeChange()
    wizardStep.value = 1
    mode.value = 'editor'
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function closeEditor() {
  mode.value = 'list'
  selected.value = null
  form.value = emptyForm()
  wizardStep.value = 1
}

function openImport() {
  importFile.value = null
  importBankId.value = filters.value.bank_id || banks.value[0]?.id || ''
  modal.value = 'import'
}

function onImportFileChange(event) {
  importFile.value = event.target.files?.[0] || null
}

async function downloadImportTemplate() {
  if (!collegeId.value) {
    error.value = 'Select a college first (Colleges → Use college).'
    return
  }
  try {
    const { blob, filename } = await api.questionImportTemplate(collegeId.value)
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = filename
    a.click()
    URL.revokeObjectURL(url)
  } catch (e) {
    error.value = e.message
  }
}

async function openVersions(row) {
  selected.value = row
  versions.value = []
  modal.value = 'versions'
  try {
    const payload = await api.questionVersions(collegeId.value, row.id)
    versions.value = payload.data || []
  } catch (e) {
    error.value = e.message
  }
}

function buildAnswerPayload() {
  if (isFillOrShort.value) {
    return {
      accepted: form.value.accepted_answers.map((a) => a.trim()).filter(Boolean),
      case_sensitive: !!form.value.case_sensitive,
    }
  }
  if (isEssay.value) {
    return {
      min_words: form.value.essay_min_words || null,
      max_words: form.value.essay_max_words || null,
      notes: form.value.essay_notes || null,
    }
  }
  if (isMatching.value) {
    return {
      pairs: form.value.match_pairs
        .map((p) => ({ left: p.left.trim(), right: p.right.trim() }))
        .filter((p) => p.left && p.right),
    }
  }
  if (isOrdering.value) {
    return {
      order: form.value.order_items.map((i) => i.trim()).filter(Boolean),
    }
  }
  return null
}

function buildMediaPayload() {
  return form.value.media
    .filter((m) => m.keep !== false || m.content_base64)
    .map((m) => {
      if (m.content_base64) {
        return {
          content_base64: m.content_base64,
          mime: m.mime || 'image/png',
          alt: m.alt || null,
        }
      }
      if (m.id) {
        return { id: m.id, keep: true, alt: m.alt || null }
      }
      return null
    })
    .filter(Boolean)
}

function buildPayload() {
  const tags = form.value.tags
    .split(',')
    .map((t) => t.trim())
    .filter(Boolean)

  const body = {
    bank_id: form.value.bank_id,
    course_id: form.value.course_id || null,
    topic_id: form.value.topic_id || null,
    type: form.value.type,
    stem: form.value.stem,
    marks: Number(form.value.marks) || 1,
    difficulty: form.value.difficulty,
    status: form.value.status,
    explanation: form.value.explanation || null,
    tags,
    media: buildMediaPayload(),
  }

  if (needsOptions.value) {
    body.options = form.value.options.map((o, i) => ({
      label: o.label || String.fromCharCode(65 + i),
      content: o.content,
      sort_order: i,
      is_correct: !!o.is_correct,
    }))
  }

  const answer = buildAnswerPayload()
  if (answer) body.answer = answer

  return body
}

function validateStep(step) {
  if (step === 1) {
    if (!form.value.bank_id) throw new Error('Select a question bank.')
    if (!form.value.type) throw new Error('Select a question type.')
  }
  if (step === 2) {
    if (!form.value.stem.trim()) throw new Error('Enter the question stem.')
    if (form.value.type === 'image' && !form.value.media.some((m) => m.keep !== false || m.content_base64)) {
      throw new Error('Image-based questions need at least one image.')
    }
  }
  if (step === 3) {
    if (needsOptions.value) {
      const filled = form.value.options.filter((o) => o.content.trim())
      if (filled.length < 2) throw new Error('Provide at least two options.')
      if (!form.value.options.some((o) => o.is_correct)) throw new Error('Mark at least one correct option.')
    }
    if (isFillOrShort.value && !form.value.accepted_answers.some((a) => a.trim())) {
      throw new Error('Add at least one accepted answer.')
    }
    if (isMatching.value) {
      const pairs = form.value.match_pairs.filter((p) => p.left.trim() && p.right.trim())
      if (pairs.length < 2) throw new Error('Add at least two matching pairs.')
    }
    if (isOrdering.value && form.value.order_items.filter((i) => i.trim()).length < 2) {
      throw new Error('Add at least two ordering steps.')
    }
  }
}

function nextStep() {
  error.value = ''
  try {
    validateStep(wizardStep.value)
    wizardStep.value = Math.min(4, wizardStep.value + 1)
  } catch (e) {
    error.value = e.message
  }
}

function prevStep() {
  error.value = ''
  wizardStep.value = Math.max(1, wizardStep.value - 1)
}

function goWizardStep(stepId) {
  error.value = ''
  if (stepId <= wizardStep.value) {
    wizardStep.value = stepId
    return
  }
  try {
    for (let i = wizardStep.value; i < stepId; i += 1) validateStep(i)
    wizardStep.value = stepId
  } catch (e) {
    error.value = e.message
  }
}

function wizardStepState(stepId) {
  if (stepId < wizardStep.value) return 'done'
  if (stepId === wizardStep.value) return 'current'
  return 'upcoming'
}

const wizardProgress = computed(() =>
  Math.round(((wizardStep.value - 1) / Math.max(1, WIZARD_STEPS.length - 1)) * 100),
)

const currentWizardStep = computed(
  () => WIZARD_STEPS.find((s) => s.id === wizardStep.value) || WIZARD_STEPS[0],
)

async function saveQuestion() {
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    validateStep(1)
    validateStep(2)
    validateStep(3)
    const body = buildPayload()
    if (selected.value) {
      await api.updateQuestion(collegeId.value, selected.value.id, body)
      notice.value = 'Question updated.'
    } else {
      await api.createQuestion(collegeId.value, body)
      notice.value = 'Question created.'
    }
    closeEditor()
    await load()
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function onImagePick(event) {
  const files = Array.from(event.target.files || [])
  files.forEach((file) => {
    if (!file.type.startsWith('image/')) return
    const reader = new FileReader()
    reader.onload = () => {
      form.value.media.push({
        preview: reader.result,
        content_base64: reader.result,
        mime: file.type,
        alt: file.name.replace(/\.[^.]+$/, ''),
        file,
      })
    }
    reader.readAsDataURL(file)
  })
  event.target.value = ''
}

function removeMedia(index) {
  form.value.media.splice(index, 1)
}

function addAccepted() {
  form.value.accepted_answers.push('')
}
function addPair() {
  form.value.match_pairs.push({ left: '', right: '' })
}
function addOrderItem() {
  form.value.order_items.push('')
}
function moveOrder(index, dir) {
  const next = index + dir
  if (next < 0 || next >= form.value.order_items.length) return
  const arr = form.value.order_items
  ;[arr[index], arr[next]] = [arr[next], arr[index]]
}

async function review(row, status) {
  error.value = ''
  try {
    await api.reviewQuestion(collegeId.value, row.id, { status })
    await load()
  } catch (e) {
    error.value = e.message
  }
}

async function exportBank() {
  error.value = ''
  try {
    const { blob, filename } = await api.exportQuestions(collegeId.value, {
      bank_id: filters.value.bank_id || undefined,
    })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = filename
    a.click()
    URL.revokeObjectURL(url)
    notice.value = 'CSV export downloaded.'
  } catch (e) {
    error.value = e.message
  }
}

async function runImport() {
  if (!importFile.value) {
    error.value = 'Choose a CSV file first.'
    return
  }
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    const body = new FormData()
    body.append('file', importFile.value)
    if (importBankId.value) body.append('bank_id', importBankId.value)
    const result = await api.importQuestions(collegeId.value, body)
    modal.value = null
    await load()
    const skipped = result.data.skipped?.length || 0
    notice.value = `Imported ${result.data.created} question(s)${skipped ? `, skipped ${skipped}` : ''}.`
  } catch (e) {
    error.value = e.message
  } finally {
    saving.value = false
  }
}

function statusTone(status) {
  if (status === 'approved') return 'pill-ok'
  if (status === 'in_review') return 'pill-azure'
  if (status === 'retired') return 'pill-slate'
  return 'pill-warn'
}

function stripHtml(html) {
  return String(html || '')
    .replace(/<[^>]+>/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()
}

const questionColumns = [
  {
    key: 'question',
    label: 'Question',
    exportValue: (row) => stripHtml(row.stem),
    class: 'row-pin',
    headerClass: 'row-pin',
  },
  {
    key: 'type',
    label: 'Type',
    value: (row) => typeLabel(row.type),
    headerClass: 'hidden lg:table-cell',
    class: 'hidden lg:table-cell text-[12px] text-muted',
  },
  {
    key: 'difficulty',
    label: 'Difficulty',
    value: (row) => row.difficulty,
    class: 'text-[12px] capitalize text-muted',
  },
  { key: 'status', label: 'Status', value: (row) => row.status },
]

const previewMatchRights = computed(() =>
  form.value.match_pairs.map((p) => p.right.trim()).filter(Boolean),
)
</script>

<template>
  <div>
    <template v-if="mode === 'list'">
      <PageHeader
        title="Questions"
        description="Author, review, version, and import institutional exam questions."
        :icon="Layers3"
      >
        <template #actions>
          <button type="button" class="btn btn-secondary" @click="catalogLoaded = false; load()">
            <RefreshCw :size="14" /> Refresh
          </button>
          <button type="button" class="btn btn-secondary" :disabled="!collegeId" @click="exportBank">
            <Download :size="14" /> Export CSV
          </button>
          <button type="button" class="btn btn-secondary" :disabled="!collegeId" @click="openImport">
            <Upload :size="14" /> Import CSV
          </button>
          <button type="button" class="btn btn-primary" :disabled="!collegeId || !banks.length" @click="openCreate">
            <Plus :size="14" /> Add question
          </button>
        </template>
      </PageHeader>

      <p v-if="error" class="module-error">{{ error }}</p>
      <p v-if="notice" class="module-notice">{{ notice }}</p>

      <DataTable
        title="Questions"
        :hint="pageHint"
        filename="questions"
        :columns="questionColumns"
        :rows="questions"
        :loading="loading"
        :q="filters.q"
        :filters="filters"
        :selects="filterSelects"
        search-placeholder="Search stem text"
        empty-title="No questions yet"
        :empty-description="banks.length ? 'Create a question or import a JSON pack.' : 'Create a question bank under Banks first.'"
        :server-meta="meta"
        @search="setFilter('q', $event)"
        @filter="setFilter"
        @page-change="goToPage"
        @per-page-change="changePerPage"
        @row-click="openEdit"
      >
        <template #cell-question="{ row }">
          <div class="flex items-start gap-2.5">
            <RowActions :menu-id="row.id" :label="typeLabel(row.type)" :items="questionActions(row)" />
            <span class="min-w-0">
              <span class="block text-[12.5px] font-semibold text-ink line-clamp-2">
                {{ stripHtml(row.stem) }}
              </span>
              <span class="mt-0.5 block text-[11px] text-muted">
                {{ row.bank?.name || '—' }} · v{{ row.version }}
                <template v-if="row.topic"> · {{ row.topic.name }}</template>
              </span>
            </span>
          </div>
        </template>
        <template #cell-status="{ row }">
          <span class="status-pill" :class="statusTone(row.status)">{{ row.status }}</span>
        </template>
      </DataTable>
    </template>

    <template v-else>
      <div class="question-editor cbt-wizard" style="--cbt-wizard-steps: 4">
      <PageHeader
        :title="selected ? 'Edit question' : 'Add question'"
        :description="currentWizardStep.hint"
        :icon="Layers3"
      >
        <template #actions>
          <button type="button" class="btn btn-secondary" :disabled="saving" @click="closeEditor">
            <ArrowLeft :size="14" /> Back to list
          </button>
        </template>
      </PageHeader>

      <p v-if="error" class="module-error">{{ error }}</p>

      <nav class="cbt-wizard__stepper" aria-label="Question authoring steps">
        <ol class="cbt-wizard__track">
          <li
            v-for="(step, index) in WIZARD_STEPS"
            :key="step.id"
            class="cbt-wizard__step"
            :class="`is-${wizardStepState(step.id)}`"
          >
            <button
              type="button"
              class="cbt-wizard__step-btn"
              :aria-current="wizardStep === step.id ? 'step' : undefined"
              @click="goWizardStep(step.id)"
            >
              <span class="cbt-wizard__marker">
                <Check v-if="wizardStepState(step.id) === 'done'" :size="12" stroke-width="2.5" />
                <template v-else>{{ index + 1 }}</template>
              </span>
              <span class="cbt-wizard__step-copy">
                <span class="cbt-wizard__step-title">{{ step.title }}</span>
                <span class="cbt-wizard__step-hint">{{ step.hint }}</span>
              </span>
            </button>
            <span
              v-if="index < WIZARD_STEPS.length - 1"
              class="cbt-wizard__arrow"
              :class="{ 'is-lit': wizardStep > step.id }"
              aria-hidden="true"
            >
              <ChevronRight :size="16" stroke-width="2.2" />
            </span>
          </li>
        </ol>
      </nav>

      <div class="cbt-wizard__layout question-editor-layout">
        <section class="cbt-wizard__main" :key="wizardStep">
          <div class="cbt-wizard__watermark" aria-hidden="true">
            {{ String(wizardStep).padStart(2, '0') }}
          </div>
          <header class="cbt-wizard__panel-head">
            <div class="cbt-wizard__panel-heading">
              <span class="cbt-wizard__panel-icon">
                <component :is="currentWizardStep.icon" :size="18" stroke-width="2.2" />
              </span>
              <div>
                <h2 class="cbt-wizard__panel-title">{{ currentWizardStep.title }}</h2>
                <p class="cbt-wizard__panel-hint">{{ currentWizardStep.hint }}</p>
              </div>
            </div>
            <span class="cbt-wizard__panel-count">
              {{ wizardStep }}
              <small>/ {{ WIZARD_STEPS.length }}</small>
            </span>
          </header>
          <div class="cbt-wizard__panel-body question-editor-body">
          <div class="space-y-3">
            <!-- Step 1 -->
            <div v-show="wizardStep === 1" class="question-editor-fields grid gap-2.5 sm:grid-cols-2">
              <label>
                Bank
                <select v-select2 v-model="form.bank_id" class="control" required>
                  <option v-for="b in banks" :key="b.id" :value="b.id">{{ b.name }}</option>
                </select>
              </label>
              <label>
                Type
                <select v-select2 v-model="form.type" class="control">
                  <option v-for="t in TYPE_OPTIONS" :key="t.value" :value="t.value">{{ t.label }}</option>
                </select>
              </label>
              <label>
                Course
                <select v-select2 v-model="form.course_id" class="control">
                  <option value="">—</option>
                  <option v-for="c in academic.courses" :key="c.id" :value="c.id">{{ c.code }}</option>
                </select>
              </label>
              <label>
                Topic
                <select v-select2 v-model="form.topic_id" class="control">
                  <option value="">—</option>
                  <option v-for="t in topics" :key="t.id" :value="t.id">{{ t.name }}</option>
                </select>
              </label>
              <label>
                Marks
                <input v-model.number="form.marks" type="number" min="0" step="0.5" class="control" placeholder="e.g. 1" />
              </label>
              <label>
                Difficulty
                <select v-select2 v-model="form.difficulty" class="control">
                  <option value="easy">Easy</option>
                  <option value="medium">Medium</option>
                  <option value="hard">Hard</option>
                </select>
              </label>
              <label>
                Status
                <select v-select2 v-model="form.status" class="control">
                  <option value="draft">Draft</option>
                  <option value="in_review">In review</option>
                  <option value="approved">Approved</option>
                  <option value="retired">Retired</option>
                </select>
              </label>
              <label>
                Tags
                <input v-model="form.tags" class="control" placeholder="hardware, intro" />
              </label>
            </div>

            <!-- Step 2 -->
            <div v-show="wizardStep === 2" class="question-editor-fields space-y-3">
              <label>
                Question stem
                <textarea v-model="form.stem" class="control min-h-32" rows="6" placeholder="Write the question candidates will see…" />
              </label>

              <div class="space-y-2">
                <div class="flex items-center justify-between gap-2">
                  <p class="text-[12px] font-semibold text-ink">
                    {{ form.type === 'image' ? 'Question image(s)' : 'Optional images' }}
                  </p>
                  <label class="btn btn-sm btn-secondary cursor-pointer">
                    <ImagePlus :size="14" />
                    Add image
                    <input type="file" accept="image/*" multiple class="hidden" @change="onImagePick" />
                  </label>
                </div>
                <p class="text-[12px] text-muted">
                  {{ form.type === 'image' ? 'Required for image-based questions.' : 'Attach diagrams or figures if needed.' }}
                </p>
                <div v-if="form.media.filter((m) => m.keep !== false).length" class="grid gap-3 sm:grid-cols-2">
                  <div
                    v-for="(m, index) in form.media"
                    :key="m.id || index"
                    class="rounded-panel border border-line p-2"
                  >
                    <img :src="m.preview || m.url" alt="" class="mb-2 max-h-40 w-full rounded object-contain bg-canvas" />
                    <input v-model="m.alt" class="control mb-2" placeholder="Image description (alt text)" />
                    <button type="button" class="btn btn-sm btn-secondary" @click="removeMedia(index)">
                      <Trash2 :size="14" /> Remove
                    </button>
                  </div>
                </div>
              </div>
            </div>

            <!-- Step 3 -->
            <div v-show="wizardStep === 3" class="question-editor-fields space-y-3">
              <div v-if="needsOptions" class="space-y-2">
                <div class="flex items-center justify-between">
                  <p class="text-[12px] font-semibold text-ink">Options</p>
                  <button type="button" class="btn btn-sm btn-secondary" @click="addOption">Add option</button>
                </div>
                <div
                  v-for="(opt, index) in form.options"
                  :key="index"
                  class="grid grid-cols-[44px_minmax(0,1fr)_auto] items-center gap-1.5"
                >
                  <input v-model="opt.label" class="control" maxlength="4" placeholder="A" />
                  <input v-model="opt.content" class="control" :placeholder="`Option ${opt.label || index + 1}`" />
                  <label class="choice !gap-1.5 !px-1.5 !py-1">
                    <input
                      :type="form.type === 'multiple_select' ? 'checkbox' : 'radio'"
                      :name="form.type === 'multiple_select' ? undefined : 'correct-option'"
                      :checked="opt.is_correct"
                      @change="form.type === 'multiple_select' ? (opt.is_correct = $event.target.checked) : setSingleCorrect(index)"
                    />
                    <span class="text-[12px] text-muted">Correct</span>
                  </label>
                </div>
              </div>

              <div v-if="isFillOrShort" class="space-y-2">
                <div class="flex items-center justify-between">
                  <p class="text-[12px] font-semibold text-ink">Accepted answers</p>
                  <button type="button" class="btn btn-sm btn-secondary" @click="addAccepted">Add answer</button>
                </div>
                <div v-for="(_, index) in form.accepted_answers" :key="index" class="flex gap-2">
                  <input v-model="form.accepted_answers[index]" class="control" :placeholder="`Accepted answer ${index + 1}`" />
                  <button
                    type="button"
                    class="btn btn-sm btn-secondary"
                    :disabled="form.accepted_answers.length <= 1"
                    @click="form.accepted_answers.splice(index, 1)"
                  >
                    <Trash2 :size="14" />
                  </button>
                </div>
                <label class="choice">
                  <input v-model="form.case_sensitive" type="checkbox" />
                  <span class="text-[12px] text-muted">Case sensitive</span>
                </label>
              </div>

              <div v-if="isEssay" class="grid gap-3 sm:grid-cols-2">
                <label>
                  Minimum words
                  <input v-model.number="form.essay_min_words" type="number" min="0" class="control" placeholder="Optional" />
                </label>
                <label>
                  Maximum words
                  <input v-model.number="form.essay_max_words" type="number" min="0" class="control" placeholder="Optional" />
                </label>
                <label class="sm:col-span-2">
                  Marker notes / rubric
                  <textarea v-model="form.essay_notes" class="control" rows="3" placeholder="Guidance for markers (not shown to candidates)" />
                </label>
              </div>

              <div v-if="isMatching" class="space-y-2">
                <div class="flex items-center justify-between">
                  <p class="text-[12px] font-semibold text-ink">Matching pairs</p>
                  <button type="button" class="btn btn-sm btn-secondary" @click="addPair">Add pair</button>
                </div>
                <div
                  v-for="(pair, index) in form.match_pairs"
                  :key="index"
                  class="grid gap-2 sm:grid-cols-[1fr_1fr_auto]"
                >
                  <input v-model="pair.left" class="control" placeholder="Left item (prompt)" />
                  <input v-model="pair.right" class="control" placeholder="Right item (match)" />
                  <button
                    type="button"
                    class="btn btn-sm btn-secondary"
                    :disabled="form.match_pairs.length <= 2"
                    @click="form.match_pairs.splice(index, 1)"
                  >
                    <Trash2 :size="14" />
                  </button>
                </div>
              </div>

              <div v-if="isOrdering" class="space-y-2">
                <div class="flex items-center justify-between">
                  <p class="text-[12px] font-semibold text-ink">Correct order</p>
                  <button type="button" class="btn btn-sm btn-secondary" @click="addOrderItem">Add step</button>
                </div>
                <p class="text-[12px] text-muted">List steps in the correct sequence. Candidates will see them shuffled.</p>
                <div v-for="(_, index) in form.order_items" :key="index" class="flex gap-2">
                  <span class="flex w-8 items-center justify-center text-[12px] text-muted">{{ index + 1 }}</span>
                  <input v-model="form.order_items[index]" class="control" :placeholder="`Step ${index + 1}`" />
                  <button type="button" class="btn btn-sm btn-secondary" :disabled="index === 0" @click="moveOrder(index, -1)">↑</button>
                  <button type="button" class="btn btn-sm btn-secondary" :disabled="index === form.order_items.length - 1" @click="moveOrder(index, 1)">↓</button>
                  <button
                    type="button"
                    class="btn btn-sm btn-secondary"
                    :disabled="form.order_items.length <= 2"
                    @click="form.order_items.splice(index, 1)"
                  >
                    <Trash2 :size="14" />
                  </button>
                </div>
              </div>

              <label>
                Explanation (admin / markers only)
                <textarea v-model="form.explanation" class="control" rows="2" placeholder="Why the answer is correct…" />
              </label>
            </div>

            <!-- Step 4 save actions -->
            <div v-show="wizardStep === 4" class="space-y-3">
              <p class="text-[13px] text-muted">
                Review the live preview on the right, then save. Editing an approved question creates a new version.
              </p>
            </div>
          </div>
          </div>

          <footer class="cbt-wizard__footer">
            <button type="button" class="btn btn-secondary" :disabled="wizardStep <= 1 || saving" @click="prevStep">
              <ChevronLeft :size="14" />
              Back
            </button>
            <button
              v-if="wizardStep < 4"
              type="button"
              class="btn btn-primary"
              :disabled="saving"
              @click="nextStep"
            >
              Continue
              <ChevronRight :size="14" />
            </button>
            <button
              v-else
              type="button"
              class="btn btn-primary"
              :disabled="saving"
              @click="saveQuestion"
            >
              {{ saving ? 'Saving…' : selected ? 'Save changes' : 'Create question' }}
            </button>
          </footer>
        </section>

        <!-- Live preview -->
        <aside class="cbt-wizard__rail question-editor-preview is-open">
          <div class="cbt-wizard__rail-card question-editor-body">
            <p class="cbt-wizard__rail-title">Candidate preview</p>
            <p class="cbt-wizard__rail-progress">How it appears in the exam</p>
          <div class="space-y-2.5 text-[13px]">
            <p class="micro-sm text-faint">{{ typeLabel(form.type) }} · {{ form.marks }} mark(s)</p>
            <div class="prose-stem text-ink" v-html="form.stem || '<p class=\'text-muted\'>Stem preview…</p>'" />

            <div v-if="form.media.length" class="space-y-2">
              <img
                v-for="(m, i) in form.media.filter((x) => x.keep !== false)"
                :key="i"
                :src="m.preview || m.url"
                :alt="m.alt || ''"
                class="max-h-48 w-full rounded-panel border border-line object-contain bg-canvas"
              />
            </div>

            <div v-if="needsOptions" class="space-y-1.5">
              <label
                v-for="(opt, index) in form.options.filter((o) => o.content.trim())"
                :key="index"
                class="flex items-start gap-2 rounded-[10px] border border-line px-2.5 py-1.5"
              >
                <input
                  disabled
                  :type="form.type === 'multiple_select' ? 'checkbox' : 'radio'"
                  class="mt-1"
                />
                <span><b class="mr-1">{{ opt.label }}.</b>{{ opt.content }}</span>
              </label>
            </div>

            <div v-if="isFillOrShort" class="space-y-2">
              <input disabled class="control" placeholder="Candidate types answer here" />
              <p class="text-[11px] text-muted">Accepted: {{ form.accepted_answers.filter((a) => a.trim()).join(' · ') || '—' }}</p>
            </div>

            <div v-if="isEssay">
              <textarea disabled class="control" rows="4" placeholder="Candidate essay response…" />
              <p v-if="form.essay_min_words || form.essay_max_words" class="mt-1 text-[11px] text-muted">
                Words:
                <template v-if="form.essay_min_words">min {{ form.essay_min_words }}</template>
                <template v-if="form.essay_max_words"> · max {{ form.essay_max_words }}</template>
              </p>
            </div>

            <div v-if="isMatching" class="space-y-1.5">
              <div
                v-for="(pair, index) in form.match_pairs.filter((p) => p.left.trim())"
                :key="index"
                class="grid grid-cols-[1fr_1fr] items-center gap-1.5"
              >
                <div class="rounded-[10px] border border-line px-2.5 py-1.5">{{ pair.left }}</div>
                <select v-select2 disabled class="control">
                  <option>Select match…</option>
                  <option v-for="(right, ri) in previewMatchRights" :key="ri">{{ right }}</option>
                </select>
              </div>
            </div>

            <div v-if="isOrdering" class="space-y-1.5">
              <p class="text-[11px] text-muted">Candidates arrange these (shown shuffled):</p>
              <div
                v-for="(item, index) in form.order_items.filter((i) => i.trim())"
                :key="index"
                class="rounded-[10px] border border-line px-2.5 py-1.5"
              >
                {{ item }}
              </div>
            </div>
          </div>
          </div>
        </aside>
      </div>
      </div>
    </template>

    <AppModal :open="modal === 'import'" title="Import questions (CSV)" @close="modal = null">
      <div class="stack-form">
        <p class="modal-copy">
          Export and import use the same CSV columns. Download the template (or re-import an export) for the layout.
          Matching pairs use <code>Left=Right | Left2=Right2</code>. Correct options use letters like <code>B</code> or <code>A;C</code>.
          <code>bank</code> and <code>topic</code> are names (not codes).
        </p>
        <label>
          Default bank (used when bank is blank)
          <select v-select2 v-model="importBankId" class="control">
            <option value="">—</option>
            <option v-for="b in banks" :key="b.id" :value="b.id">{{ b.name }}</option>
          </select>
        </label>
        <label>
          CSV file
          <input type="file" accept=".csv,text/csv" class="control" @change="onImportFileChange" />
        </label>
      </div>
      <template #footer>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="downloadImportTemplate">
          <Download :size="14" /> Download template
        </button>
        <button type="button" class="btn btn-secondary" :disabled="saving" @click="modal = null">Cancel</button>
        <button type="button" class="btn btn-primary" :disabled="saving" @click="runImport">
          {{ saving ? 'Importing…' : 'Import' }}
        </button>
      </template>
    </AppModal>

    <AppModal :open="modal === 'versions'" title="Version history" @close="modal = null">
      <div v-if="!versions.length" class="text-[13px] text-muted">No versions found.</div>
      <ul v-else class="space-y-2">
        <li v-for="row in versions" :key="row.id" class="rounded-panel border border-line px-3 py-2.5">
          <div class="flex items-center justify-between gap-2">
            <b class="text-[13px] text-ink">Version {{ row.version }}</b>
            <span class="status-pill" :class="statusTone(row.status)">{{ row.status }}</span>
          </div>
          <p class="mt-1 line-clamp-2 text-[12px] text-muted">{{ stripHtml(row.stem) }}</p>
        </li>
      </ul>
      <template #footer>
        <button type="button" class="btn btn-secondary" @click="modal = null">Close</button>
      </template>
    </AppModal>

    <AppModal
      :open="modal === 'preview'"
      title="Candidate preview"
      subtitle="How this question appears to candidates during an exam"
      size="lg"
      @close="closePreview"
    >
      <div v-if="previewLoading" class="py-8 text-center text-[13px] text-muted">Loading preview…</div>
      <div v-else-if="preview" class="candidate-preview space-y-4 text-[13px]">
        <div class="flex flex-wrap items-center gap-2 border-b border-line pb-3">
          <span class="status-pill pill-slate">{{ typeLabel(preview.type) }}</span>
          <span class="text-muted">{{ preview.marks }} mark(s)</span>
          <span class="text-faint">·</span>
          <span class="capitalize text-muted">{{ preview.difficulty }}</span>
        </div>

        <div class="prose-stem text-[15px] leading-relaxed text-ink" v-html="preview.stem" />

        <div v-if="preview.media.length" class="space-y-2">
          <img
            v-for="m in preview.media"
            :key="m.id || m.url"
            :src="m.url"
            :alt="m.alt || ''"
            class="max-h-56 w-full rounded-panel border border-line bg-canvas object-contain"
          />
        </div>

        <div v-if="typeNeedsOptions(preview.type)" class="space-y-2">
          <label
            v-for="(opt, index) in preview.options"
            :key="index"
            class="flex cursor-default items-start gap-2.5 rounded-panel border border-line px-3 py-2.5"
          >
            <input
              disabled
              :type="preview.type === 'multiple_select' ? 'checkbox' : 'radio'"
              class="mt-1"
            />
            <span class="text-ink">
              <b class="mr-1 font-semibold">{{ opt.label }}.</b>{{ opt.content }}
            </span>
          </label>
        </div>

        <div v-else-if="['fill_blank', 'short_answer'].includes(preview.type)" class="space-y-2">
          <input disabled class="control" placeholder="Type your answer here…" />
        </div>

        <div v-else-if="preview.type === 'essay'" class="space-y-2">
          <textarea disabled class="control" rows="5" placeholder="Write your response here…" />
          <p v-if="preview.essay_min_words || preview.essay_max_words" class="text-[12px] text-muted">
            Word limit:
            <template v-if="preview.essay_min_words">min {{ preview.essay_min_words }}</template>
            <template v-if="preview.essay_max_words">
              <template v-if="preview.essay_min_words"> · </template>max {{ preview.essay_max_words }}
            </template>
          </p>
        </div>

        <div v-else-if="preview.type === 'matching'" class="space-y-2">
          <p class="text-[12px] text-muted">Match each item on the left with an option on the right.</p>
          <div
            v-for="(left, index) in preview.match_lefts"
            :key="index"
            class="grid grid-cols-1 gap-2 sm:grid-cols-2 sm:items-center"
          >
            <div class="rounded-panel border border-line px-3 py-2.5 text-ink">{{ left }}</div>
            <select v-select2 disabled class="control">
              <option>Select match…</option>
              <option v-for="(right, ri) in preview.match_rights" :key="ri">{{ right }}</option>
            </select>
          </div>
        </div>

        <div v-else-if="preview.type === 'ordering'" class="space-y-2">
          <p class="text-[12px] text-muted">Arrange the items in the correct order (shown shuffled).</p>
          <div
            v-for="(item, index) in preview.order_items"
            :key="index"
            class="rounded-panel border border-line px-3 py-2.5 text-ink"
          >
            {{ item }}
          </div>
        </div>

        <p class="rounded-panel border border-dashed border-line bg-canvas/60 px-3 py-2 text-[12px] text-muted">
          Answer keys and explanations are hidden in this preview, just as candidates would see the question.
        </p>
      </div>
      <template #footer>
        <button type="button" class="btn btn-secondary" @click="closePreview">Close</button>
        <button
          type="button"
          class="btn btn-primary"
          :disabled="!preview"
          @click="editFromPreview"
        >
          <Pencil :size="14" /> Edit question
        </button>
      </template>
    </AppModal>
  </div>
</template>
