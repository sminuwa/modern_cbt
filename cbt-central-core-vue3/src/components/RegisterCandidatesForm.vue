<script setup>
import { computed, ref, watch } from 'vue'

const KIND_OPTIONS = [
  { value: 'open', label: 'Examination' },
  { value: 'course', label: 'Course sitting' },
  { value: 'event', label: 'Event / cohort' },
]

const props = defineProps({
  form: { type: Object, required: true },
  selectedIds: { type: Array, required: true },
  candidates: { type: Array, default: () => [] },
  examinations: { type: Array, default: () => [] },
  academic: {
    type: Object,
    default: () => ({ courses: [], sessions: [], semesters: [] }),
  },
  /** Candidate ids already registered for this exam/sitting */
  registeredIds: { type: Array, default: () => [] },
  showKindSelect: { type: Boolean, default: true },
  lockExamination: { type: Boolean, default: false },
  /** When true, only Examination fields (no course/event switch) */
  examOnly: { type: Boolean, default: false },
  formId: { type: String, default: 'registration-form' },
})

const emit = defineEmits(['update:selectedIds', 'submit', 'search-candidates', 'import-course'])

const hideRegistered = ref(true)
const typeFilter = ref('')
const showAdvanced = ref(false)

const lockedExamTitle = computed(() => {
  const id = props.form.examination_id
  return props.examinations.find((e) => e.id === id)?.title || 'Current examination'
})

const registeredSet = computed(() => new Set(props.registeredIds || []))

const filteredCandidates = computed(() => {
  const q = String(props.form.candidate_q || '').trim().toLowerCase()
  const type = typeFilter.value
  let list = props.candidates || []
  if (type) list = list.filter((c) => c.candidate_type === type)
  if (hideRegistered.value) {
    list = list.filter((c) => !registeredSet.value.has(c.id))
  }
  if (q) {
    list = list.filter((c) =>
      `${c.candidate_number} ${c.first_name} ${c.last_name} ${c.email || ''}`
        .toLowerCase()
        .includes(q),
    )
  }
  return list.slice(0, 120)
})

const selectableIds = computed(() =>
  filteredCandidates.value
    .filter((c) => !registeredSet.value.has(c.id))
    .map((c) => c.id),
)

const allPickChecked = computed(() => {
  if (!selectableIds.value.length) return false
  return selectableIds.value.every((id) => props.selectedIds.includes(id))
})

const selectedNewCount = computed(() =>
  props.selectedIds.filter((id) => !registeredSet.value.has(id)).length,
)

watch(
  () => props.form.candidate_q,
  (q) => {
    emit('search-candidates', String(q || '').trim())
  },
)

function togglePick(id) {
  if (registeredSet.value.has(id)) return
  if (props.selectedIds.includes(id)) {
    emit(
      'update:selectedIds',
      props.selectedIds.filter((x) => x !== id),
    )
  } else {
    emit('update:selectedIds', [...props.selectedIds, id])
  }
}

function toggleAllPick() {
  if (allPickChecked.value) {
    const drop = new Set(selectableIds.value)
    emit(
      'update:selectedIds',
      props.selectedIds.filter((id) => !drop.has(id)),
    )
    return
  }
  const merged = new Set([...props.selectedIds, ...selectableIds.value])
  emit('update:selectedIds', [...merged])
}

function clearSelection() {
  emit('update:selectedIds', [])
}
</script>

<template>
  <form :id="formId" class="stack-form" @submit.prevent="emit('submit')">
    <div v-if="showKindSelect && !examOnly" class="reg-kind">
      <p class="reg-kind__label">Register for</p>
      <div class="reg-kind__tabs" role="tablist">
        <button
          v-for="opt in KIND_OPTIONS"
          :key="opt.value"
          type="button"
          role="tab"
          class="reg-kind__tab"
          :class="{ 'is-active': form.mode === opt.value }"
          :aria-selected="form.mode === opt.value"
          @click="form.mode = opt.value"
        >
          {{ opt.label }}
        </button>
      </div>
    </div>

    <template v-if="form.mode === 'open' || examOnly">
      <label>
        Examination
        <select
          v-if="!lockExamination"
          v-select2
          v-model="form.examination_id"
          class="control"
          required
        >
          <option value="">Select examination</option>
          <option v-for="e in examinations" :key="e.id" :value="e.id">
            {{ e.title }}
            <template v-if="e.status"> · {{ e.status }}</template>
          </option>
        </select>
        <input
          v-else
          class="control"
          type="text"
          readonly
          :value="lockedExamTitle"
        />
      </label>
      <p class="text-[12px] text-muted -mt-1">
        Candidates will be mapped to this paper for centre delivery.
      </p>
    </template>

    <template v-else-if="form.mode === 'course'">
      <div class="form-row form-row--2">
        <label>
          Course
          <select v-select2 v-model="form.course_id" class="control" required>
            <option value="">Select course</option>
            <option v-for="c in academic.courses || []" :key="c.id" :value="c.id">
              {{ c.code }} · {{ c.name }}
            </option>
          </select>
        </label>
        <label>
          Session
          <select v-select2 v-model="form.session_id" class="control" required>
            <option value="">Select session</option>
            <option v-for="s in academic.sessions || []" :key="s.id" :value="s.id">
              {{ s.code }} · {{ s.name }}
            </option>
          </select>
        </label>
      </div>
      <label>
        Semester
        <select v-select2 v-model="form.semester_id" class="control">
          <option value="">Any / none</option>
          <option v-for="s in academic.semesters || []" :key="s.id" :value="s.id">
            {{ s.name }}
          </option>
        </select>
      </label>
    </template>

    <template v-else-if="form.mode === 'event'">
      <label>
        Event label
        <input
          v-model="form.label"
          class="control"
          required
          placeholder="e.g. Staff Promotion 2026 — Controllers"
        />
      </label>
    </template>

    <div class="reg-picker">
      <div class="reg-picker__head">
        <div>
          <p class="reg-picker__title">
            Candidates
            <span class="reg-picker__count">
              {{ selectedNewCount }} selected
              <template v-if="registeredIds.length">
                · {{ registeredIds.length }} already registered
              </template>
            </span>
          </p>
        </div>
        <div class="reg-picker__tools">
          <input
            v-model="form.candidate_q"
            type="search"
            class="control reg-picker__search"
            placeholder="Search number or name…"
          />
          <select v-model="typeFilter" class="control reg-picker__type">
            <option value="">All types</option>
            <option value="student">Student</option>
            <option value="staff">Staff</option>
            <option value="external">External</option>
          </select>
        </div>
      </div>

      <div class="reg-picker__bar">
        <label class="choice">
          <input type="checkbox" :checked="allPickChecked" @change="toggleAllPick" />
          <span>Select matching ({{ selectableIds.length }})</span>
        </label>
        <label class="choice">
          <input v-model="hideRegistered" type="checkbox" />
          <span>Hide already registered</span>
        </label>
        <button
          v-if="selectedIds.length"
          type="button"
          class="btn btn-sm btn-secondary"
          @click="clearSelection"
        >
          Clear
        </button>
        <button
          v-if="(form.mode === 'open' || examOnly) && form.examination_id"
          type="button"
          class="btn btn-sm btn-secondary"
          @click="showAdvanced = !showAdvanced"
        >
          {{ showAdvanced ? 'Hide' : 'Add from course' }}
        </button>
      </div>

      <div v-if="showAdvanced && (form.mode === 'open' || examOnly)" class="reg-picker__import">
        <p class="text-[12px] text-muted mb-2">
          Pull candidates already registered for a course sitting into this exam selection.
        </p>
        <div class="form-row form-row--2">
          <label>
            Course
            <select v-select2 v-model="form.import_course_id" class="control">
              <option value="">Select course</option>
              <option v-for="c in academic.courses || []" :key="c.id" :value="c.id">
                {{ c.code }} · {{ c.name }}
              </option>
            </select>
          </label>
          <label>
            Session
            <select v-select2 v-model="form.import_session_id" class="control">
              <option value="">Select session</option>
              <option v-for="s in academic.sessions || []" :key="s.id" :value="s.id">
                {{ s.code }} · {{ s.name }}
              </option>
            </select>
          </label>
        </div>
        <button
          type="button"
          class="btn btn-secondary mt-2"
          :disabled="!form.import_course_id || !form.import_session_id"
          @click="emit('import-course')"
        >
          Add course cohort to selection
        </button>
      </div>

      <div class="reg-picker__list">
        <label
          v-for="c in filteredCandidates"
          :key="c.id"
          class="reg-picker__row"
          :class="{
            'is-registered': registeredSet.has(c.id),
            'is-selected': selectedIds.includes(c.id),
          }"
        >
          <input
            type="checkbox"
            :disabled="registeredSet.has(c.id)"
            :checked="registeredSet.has(c.id) || selectedIds.includes(c.id)"
            @change="togglePick(c.id)"
          />
          <span class="reg-picker__who min-w-0">
            <span class="reg-picker__num">{{ c.candidate_number }}</span>
            <span class="reg-picker__name">
              {{ c.first_name }} {{ c.last_name }}
              <span class="capitalize text-muted"> · {{ c.candidate_type }}</span>
            </span>
          </span>
          <span v-if="registeredSet.has(c.id)" class="status-pill pill-ok reg-picker__badge">Registered</span>
        </label>
        <p v-if="!filteredCandidates.length" class="reg-picker__empty">
          No candidates to show. Adjust search, type filter, or add people on Candidates first.
        </p>
      </div>
    </div>
  </form>
</template>

<style scoped>
.reg-kind__label {
  margin: 0 0 0.4rem;
  font-size: 12px;
  font-weight: 600;
  color: var(--ink);
}
.reg-kind__tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 0.35rem;
  margin-bottom: 0.25rem;
}
.reg-kind__tab {
  border: 1px solid var(--line);
  background: var(--canvas);
  color: var(--muted);
  border-radius: 8px;
  padding: 0.4rem 0.75rem;
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
}
.reg-kind__tab.is-active {
  background: var(--ink);
  border-color: var(--ink);
  color: var(--canvas);
}
.reg-picker {
  border: 1px solid var(--line);
  border-radius: 12px;
  background: color-mix(in srgb, var(--canvas) 88%, transparent);
  padding: 0.75rem;
}
.reg-picker__head {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 0.75rem;
  margin-bottom: 0.65rem;
}
.reg-picker__title {
  margin: 0;
  font-size: 12.5px;
  font-weight: 700;
  color: var(--ink);
}
.reg-picker__count {
  display: block;
  margin-top: 0.15rem;
  font-weight: 500;
  color: var(--muted);
  font-size: 12px;
}
.reg-picker__tools {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
}
.reg-picker__search {
  min-width: 160px;
  max-width: 220px;
}
.reg-picker__type {
  min-width: 110px;
  max-width: 140px;
}
.reg-picker__bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.65rem 1rem;
  margin-bottom: 0.55rem;
}
.reg-picker__import {
  margin-bottom: 0.65rem;
  padding: 0.65rem;
  border-radius: 10px;
  border: 1px dashed var(--line);
}
.reg-picker__list {
  max-height: 16rem;
  overflow: auto;
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
}
.reg-picker__row {
  display: flex;
  align-items: center;
  gap: 0.65rem;
  padding: 0.45rem 0.55rem;
  border-radius: 8px;
  border: 1px solid transparent;
  cursor: pointer;
}
.reg-picker__row:hover {
  background: color-mix(in srgb, var(--ink) 4%, transparent);
}
.reg-picker__row.is-selected {
  border-color: color-mix(in srgb, var(--ink) 18%, var(--line));
  background: color-mix(in srgb, var(--ink) 5%, transparent);
}
.reg-picker__row.is-registered {
  opacity: 0.72;
  cursor: default;
}
.reg-picker__num {
  display: block;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12px;
  font-weight: 700;
  color: var(--ink);
}
.reg-picker__name {
  display: block;
  font-size: 12px;
  color: var(--muted);
}
.reg-picker__badge {
  margin-left: auto;
  flex-shrink: 0;
}
.reg-picker__empty {
  margin: 0;
  padding: 1rem 0.35rem;
  font-size: 12px;
  color: var(--muted);
}
</style>
