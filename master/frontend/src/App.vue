<script setup lang="ts">
const title = 'CBT Master Frontend'
</script>

<template>
  <main class="min-h-screen bg-slate-50 text-slate-900 flex items-center justify-center p-8">
    <div class="max-w-xl w-full space-y-4">
      <p class="text-sm font-medium tracking-wide uppercase text-slate-500">
        Master Platform
      </p>
      <h1 class="text-3xl font-semibold tracking-tight">{{ title }}</h1>
      <p class="text-slate-600 leading-relaxed">
        Vue 3 + TypeScript + Tailwind scaffold. API calls should target the Laravel
        backend on port 8000. Follow <code class="text-sm bg-slate-200 px-1.5 py-0.5 rounded">docs/phases</code>
        starting at Phase 01.
      </p>
    </div>
  </main>
</template>
