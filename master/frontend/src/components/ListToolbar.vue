<script setup>
import { onBeforeUnmount, ref, watch } from 'vue'
import { Search, X } from 'lucide-vue-next'

const props = defineProps({
  q: { type: String, default: '' },
  filters: { type: Object, default: () => ({}) },
  placeholder: { type: String, default: 'Search…' },
  selects: { type: Array, default: () => [] },
})

const emit = defineEmits(['search', 'filter'])

const local = ref(props.q)
let debounce

watch(
  () => props.q,
  (value) => {
    if (value !== local.value) local.value = value
  },
)

watch(local, (value) => {
  window.clearTimeout(debounce)
  debounce = window.setTimeout(() => emit('search', value.trim()), 250)
})

function submit() {
  window.clearTimeout(debounce)
  emit('search', local.value.trim())
}

function clear() {
  local.value = ''
  submit()
}

onBeforeUnmount(() => window.clearTimeout(debounce))
</script>

<template>
  <div
    class="list-toolbar flex flex-col gap-3 border-b border-line px-4 py-3.5 lg:flex-row lg:items-center lg:justify-between"
  >
    <div class="relative w-full lg:max-w-[340px]">
      <span class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-faint">
        <Search :size="15" />
      </span>
      <input
        v-model="local"
        type="search"
        class="control pl-9 pr-10"
        :placeholder="placeholder"
        aria-label="Search"
        @keydown.enter.prevent="submit"
      />
      <button
        v-if="local"
        type="button"
        class="absolute right-1 top-1/2 grid h-8 w-8 -translate-y-1/2 place-items-center rounded-chip text-faint transition hover:bg-canvas hover:text-ink"
        aria-label="Clear search"
        @click="clear"
      >
        <X :size="14" />
      </button>
    </div>

    <div v-if="selects.length" class="flex flex-wrap items-center gap-3">
      <label v-for="select in selects" :key="select.key" class="flex items-center gap-2">
        <span class="text-[10px] font-semibold uppercase tracking-[0.12em] text-faint">
          {{ select.label }}
        </span>
        <select v-select2
          class="control w-auto min-w-[132px]"
          :value="filters[select.key] ?? ''"
          :aria-label="select.label"
          @change="emit('filter', select.key, $event.target.value)"
        >
          <option value="">All</option>
          <option v-for="option in select.options" :key="option.value" :value="option.value">
            {{ option.label }}
          </option>
        </select>
      </label>
    </div>
  </div>
</template>
