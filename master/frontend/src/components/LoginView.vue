<script setup>
import { ref } from 'vue'
import { GraduationCap } from 'lucide-vue-next'
import { api } from '../api'
import { syncTenantId } from '../tenant'
import AcademicBackdrop from './AcademicBackdrop.vue'
import { useTheme } from '../composables/useTheme'

useTheme()

const emit = defineEmits(['authenticated', 'navigate'])
const email = ref('admin@cbt.local')
const password = ref('password')
const loading = ref(false)
const error = ref('')

function go(path) {
  emit('navigate', path)
}

async function submit() {
  loading.value = true
  error.value = ''
  try {
    const payload = await api.login(email.value, password.value)
    localStorage.setItem('cbt_token', payload.data.token)
    const me = await api.me()
    await syncTenantId(me.data)
    emit('authenticated', me.data)
  } catch (e) {
    error.value = e.message || 'Login failed'
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="login-screen relative min-h-screen bg-paper text-ink">
    <AcademicBackdrop />

    <main class="relative z-10 grid min-h-screen place-items-center px-6 py-8">
      <form
        class="login-card w-full max-w-[440px]"
        novalidate
        @submit.prevent="submit"
      >
        <div class="mb-5 flex items-center gap-3">
          <span class="login-brand-mark">
            <GraduationCap :size="18" stroke-width="2.25" />
          </span>
          <div>
            <strong class="block font-display text-[15px] font-extrabold tracking-tight text-ink">
              CBT Central Core
            </strong>
            <span class="text-[10px] tracking-[0.16em] text-faint uppercase">Admin portal</span>
          </div>
        </div>

        <h1 class="font-display text-[30px] font-bold leading-none tracking-[-0.035em] text-ink">
          Sign in
        </h1>
        <p class="mb-5 mt-2.5 text-[13.5px] leading-relaxed text-muted">
          Sign in with a platform or college staff account to manage examinations.
        </p>

        <label class="mb-3.5 flex flex-col gap-1.5 text-[12.5px] font-semibold tracking-[0.01em] text-muted" for="email">
          Email
          <input
            id="email"
            v-model="email"
            type="email"
            autocomplete="username"
            required
            class="control"
            placeholder="you@college.edu"
          />
        </label>

        <label class="mb-4 flex flex-col gap-1.5 text-[12.5px] font-semibold tracking-[0.01em] text-muted" for="password">
          Password
          <input
            id="password"
            v-model="password"
            type="password"
            autocomplete="current-password"
            required
            class="control"
            placeholder="Enter your password"
          />
        </label>

        <p v-if="error" class="module-error mb-3.5" role="alert">{{ error }}</p>

        <button type="submit" class="btn btn-primary w-full min-h-[42px]" :disabled="loading">
          {{ loading ? 'Signing in…' : 'Sign in' }}
        </button>

        <p class="mt-4 text-center text-[12.5px] text-muted">
          New institution?
          <button type="button" class="public-link inline px-1" @click="go('/register')">
            Register here
          </button>
          ·
          <button type="button" class="public-link inline px-1" @click="go('/')">
            Home
          </button>
        </p>

        <div class="mt-5 space-y-1.5 text-center text-[11.5px] leading-relaxed text-faint">
          <p>Demo passwords are all <span class="font-mono text-muted">password</span></p>
          <p><span class="font-mono text-muted">admin@cbt.local</span> · platform</p>
          <p><span class="font-mono text-muted">college.admin@fct.local</span> · college admin</p>
          <p><span class="font-mono text-muted">lecturer@fct.local</span> · lecturer (CSC101)</p>
        </div>
      </form>
    </main>
  </div>
</template>
