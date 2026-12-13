<script setup>
import { computed, ref, watch } from 'vue'
import {
  ArrowLeft,
  ArrowRight,
  CheckCircle2,
} from 'lucide-vue-next'
import { api } from '../api'

const emit = defineEmits(['navigate'])

const STEP_COUNT = 2
const step = ref(1)
const form = ref({
  institution_name: '',
  institution_code: '',
  contact_name: '',
  contact_email: '',
  contact_phone: '',
})
const loading = ref(false)
const error = ref('')
const done = ref(null)

const stepMeta = [
  {
    n: 1,
    title: 'Your institution',
    lede: 'Enter your college or exam board name to begin.',
  },
  {
    n: 2,
    title: 'Primary contact',
    lede: 'Who should we reach about this college?',
  },
]

const currentMeta = computed(() => stepMeta[step.value - 1])

function go(path) {
  emit('navigate', path)
}

/** Build a short tenant code from the institution name. */
function generateInstitutionCode(name) {
  const stop = new Set(['of', 'the', 'and', 'for', 'in', 'at', 'a', 'an', 'to', '&'])
  const words = String(name || '')
    .normalize('NFKD')
    .replace(/[^\w\s-]/g, ' ')
    .trim()
    .split(/[\s-_]+/)
    .filter(Boolean)
  if (!words.length) return ''

  const significant = words.filter((w) => !stop.has(w.toLowerCase()))
  const pool = significant.length ? significant : words

  let code = pool
    .map((w) => w[0] || '')
    .join('')
    .toUpperCase()
    .replace(/[^A-Z0-9]/g, '')

  if (code.length < 3) {
    const compact = pool.join('').replace(/[^a-zA-Z0-9]/g, '').toUpperCase()
    code = compact.slice(0, Math.min(6, Math.max(3, compact.length)))
  }

  return code.slice(0, 12)
}

watch(
  () => form.value.institution_name,
  (name) => {
    form.value.institution_code = generateInstitutionCode(name)
  },
)

function validateStep(n) {
  error.value = ''
  if (n === 1) {
    if (!form.value.institution_name.trim()) {
      error.value = 'Institution name is required.'
      return false
    }
    form.value.institution_code = generateInstitutionCode(form.value.institution_name)
    if (form.value.institution_code.trim().length < 2) {
      error.value = 'Enter a fuller institution name so we can create an ID.'
      return false
    }
    return true
  }
  if (n === 2) {
    if (!form.value.contact_name.trim()) {
      error.value = 'Contact name is required.'
      return false
    }
    if (!form.value.contact_email.trim()) {
      error.value = 'Contact email is required.'
      return false
    }
    if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(form.value.contact_email.trim())) {
      error.value = 'Enter a valid contact email.'
      return false
    }
    if (!form.value.contact_phone.trim()) {
      error.value = 'Phone number is required.'
      return false
    }
    return true
  }
  return true
}

function nextStep() {
  if (!validateStep(step.value)) return
  if (step.value < STEP_COUNT) step.value += 1
}

function prevStep() {
  error.value = ''
  if (step.value > 1) step.value -= 1
}

async function submit() {
  if (!validateStep(1) || !validateStep(2)) {
    if (!validateStep(1)) step.value = 1
    else step.value = 2
    return
  }
  loading.value = true
  error.value = ''
  try {
    const payload = await api.applyInstitution({
      institution_name: form.value.institution_name.trim(),
      institution_code: form.value.institution_code.trim().toUpperCase(),
      city: null,
      country: 'NG',
      website: null,
      contact_name: form.value.contact_name.trim(),
      contact_email: form.value.contact_email.trim(),
      contact_phone: form.value.contact_phone.trim(),
      notes: null,
    })
    done.value = payload.data || payload
  } catch (e) {
    error.value = e.message || 'Could not submit application.'
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="public-site public-register-page">
    <main class="public-register">
      <div class="public-register-top">
        <button type="button" class="public-back" @click="go('/')">
          <ArrowLeft :size="15" aria-hidden="true" />
          Back to home
        </button>
        <button type="button" class="public-link" @click="go('/login')">Staff sign in</button>
      </div>

      <div v-if="done" class="public-success" role="status">
        <div class="public-card-brand">
          <span class="pl-brand-mark" aria-hidden="true">CBT</span>
          <div>
            <strong>CBT Exam Suite</strong>
            <span>College registration</span>
          </div>
        </div>
        <CheckCircle2 :size="28" aria-hidden="true" />
        <h1>College registered</h1>
        <p>
          {{ done.message || 'Your college is registered and active.' }}
        </p>
        <p v-if="done.college" class="public-success-meta">
          <span>{{ done.college.name }}</span>
          <span class="mono">{{ done.college.code }}</span>
          <span class="pill pill-ok">{{ done.college.status }}</span>
        </p>
        <div class="public-hero-actions">
          <button type="button" class="pl-btn pl-btn-primary" @click="go('/')">Return home</button>
          <button type="button" class="pl-btn pl-btn-ghost" @click="go('/login')">Staff sign in</button>
        </div>
      </div>

      <form v-else class="public-form" novalidate @submit.prevent="step === STEP_COUNT ? submit() : nextStep()">
        <div class="public-card-brand">
          <span class="pl-brand-mark" aria-hidden="true">CBT</span>
          <div>
            <strong>CBT Exam Suite</strong>
            <span>College registration</span>
          </div>
        </div>

        <div class="public-steps-bar" aria-label="Registration progress">
          <div
            v-for="s in STEP_COUNT"
            :key="s"
            class="public-step-pill"
            :class="{ 'is-active': step === s, 'is-done': step > s }"
          >
            <span>{{ s }}</span>
            {{ stepMeta[s - 1].title }}
          </div>
        </div>

        <h1>{{ currentMeta.title }}</h1>
        <p class="public-form-lede">{{ currentMeta.lede }}</p>

        <p v-if="error" class="public-form-error" role="alert">{{ error }}</p>

        <fieldset v-show="step === 1">
          <label>
            Institution name
            <input
              v-model="form.institution_name"
              type="text"
              required
              maxlength="255"
              placeholder="Kaduna College of Education"
              autocomplete="organization"
            />
          </label>
        </fieldset>

        <fieldset v-show="step === 2">
          <label>
            Full name
            <input
              v-model="form.contact_name"
              type="text"
              required
              maxlength="255"
              autocomplete="name"
              placeholder="Dr. Amina Bello"
            />
          </label>
          <label>
            Contact email
            <input
              v-model="form.contact_email"
              type="email"
              required
              maxlength="255"
              autocomplete="email"
              placeholder="exams@college.edu.ng"
            />
          </label>
          <label>
            Phone number
            <input
              v-model="form.contact_phone"
              type="tel"
              required
              maxlength="40"
              autocomplete="tel"
              placeholder="+234…"
            />
          </label>
        </fieldset>

        <div class="public-form-actions">
          <button
            v-if="step > 1"
            type="button"
            class="pl-btn pl-btn-ghost"
            @click="prevStep"
          >
            <ArrowLeft :size="15" aria-hidden="true" />
            Back
          </button>
          <button
            v-if="step < STEP_COUNT"
            type="submit"
            class="pl-btn pl-btn-primary"
          >
            Next
            <ArrowRight :size="15" aria-hidden="true" />
          </button>
          <button
            v-else
            type="submit"
            class="pl-btn pl-btn-primary"
            :disabled="loading"
          >
            {{ loading ? 'Submitting…' : 'Submit application' }}
          </button>
        </div>
      </form>
    </main>
  </div>
</template>
