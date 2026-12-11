<script setup>
import { onBeforeUnmount, watch } from 'vue'
import { X } from 'lucide-vue-next'

const props = defineProps({
  open: { type: Boolean, default: false },
  title: { type: String, required: true },
  subtitle: { type: String, default: '' },
  size: { type: String, default: 'md' }, // sm | md | lg
  danger: { type: Boolean, default: false },
  closeOnBackdrop: { type: Boolean, default: true },
})

const emit = defineEmits(['close'])

const sizes = {
  sm: 'max-w-lg',
  md: 'max-w-2xl',
  lg: 'max-w-4xl',
}

function close() {
  emit('close')
}

function onKey(event) {
  if (event.key === 'Escape' && props.open) close()
}

watch(
  () => props.open,
  (isOpen) => {
    document.body.style.overflow = isOpen ? 'hidden' : ''
    if (isOpen) window.addEventListener('keydown', onKey)
    else window.removeEventListener('keydown', onKey)
  },
)

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
  document.body.style.overflow = ''
})
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="modal-scrim fixed inset-0 z-[80] flex items-start justify-center overflow-y-auto p-3 sm:p-6"
      role="presentation"
      @click.self="closeOnBackdrop && close()"
    >
      <div
        role="dialog"
        aria-modal="true"
        :aria-label="title"
        class="modal-dialog relative my-auto w-full overflow-visible"
        :class="[sizes[size] || sizes.md, { 'border-danger/30': danger }]"
        @click.stop
      >
        <header class="flex items-start justify-between gap-3 border-b border-line bg-canvas/35 px-4 py-3.5 sm:px-5">
          <div class="min-w-0">
            <h2 class="text-[14.5px] font-bold tracking-[-0.015em] text-ink">{{ title }}</h2>
            <p v-if="subtitle" class="mt-1 text-[12px] leading-snug text-muted">{{ subtitle }}</p>
          </div>
          <button type="button" class="icon-btn" aria-label="Close" @click="close">
            <X :size="16" />
          </button>
        </header>

        <div class="max-h-[72vh] overflow-y-auto overflow-x-visible p-4 sm:p-5">
          <slot />
        </div>

        <footer
          v-if="$slots.footer"
          class="flex flex-wrap items-center justify-end gap-2 border-t border-line bg-canvas/25 px-4 py-3.5 sm:px-5"
        >
          <slot name="footer" />
        </footer>
      </div>
    </div>
  </Teleport>
</template>
