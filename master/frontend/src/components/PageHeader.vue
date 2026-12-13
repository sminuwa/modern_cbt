<script setup>
defineProps({
  title: { type: String, required: true },
  description: { type: String, default: '' },
  icon: { type: [Object, Function], default: null },
})
</script>

<template>
  <header class="mb-5 flex flex-wrap items-end justify-between gap-4">
    <div class="min-w-0">
      <h1
        class="flex flex-wrap items-center gap-2.5 font-display text-[22px] font-bold leading-none tracking-[-0.03em] text-ink sm:text-[24px]"
      >
        <span v-if="icon" class="page-heading-mark" aria-hidden="true">
          <component :is="icon" :size="15" stroke-width="2.25" />
        </span>
        {{ title }}
      </h1>
      <p v-if="description" class="mt-1.5 max-w-[680px] text-[13px] leading-relaxed text-muted">
        {{ description }}
      </p>
    </div>
    <div v-if="$slots.actions" class="flex flex-wrap items-center gap-2">
      <slot name="actions" />
    </div>
  </header>
</template>
