<script setup>
defineProps({
  title: { type: String, required: true },
  hint: { type: String, default: '' },
  bodyClass: { type: String, default: '' },
})
</script>

<template>
  <section class="panel flex flex-col overflow-hidden">
    <header class="flex shrink-0 items-center justify-between gap-3 border-b border-line px-4 py-3.5 sm:px-5">
      <div class="min-w-0">
        <h2 class="font-display text-[15px] font-bold tracking-[-0.02em] text-ink">
          {{ title }}
          <span v-if="hint" class="ml-1.5 text-[12px] font-medium text-muted">{{ hint }}</span>
        </h2>
      </div>
      <div v-if="$slots.actions" class="flex shrink-0 items-center gap-2">
        <slot name="actions" />
      </div>
    </header>
    <div class="min-h-0 flex-1" :class="bodyClass">
      <slot />
    </div>
  </section>
</template>
