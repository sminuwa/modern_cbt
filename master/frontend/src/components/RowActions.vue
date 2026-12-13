<script>
import { ref } from 'vue'

export const openMenuId = ref(null)
</script>

<script setup>
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { ChevronDown } from 'lucide-vue-next'

const props = defineProps({
  menuId: { type: String, required: true },
  label: { type: String, required: true },
  items: { type: Array, default: () => [] },
})

const buttonEl = ref(null)
const menuEl = ref(null)
const top = ref(0)
const left = ref(0)
const caret = ref(16)
const placement = ref('below')

const open = computed(() => openMenuId.value === props.menuId)
const visibleItems = computed(() => props.items.filter((item) => item && item.show !== false))

function place() {
  const button = buttonEl.value
  const menu = menuEl.value
  if (!button || !menu) return

  const rect = button.getBoundingClientRect()
  const width = menu.offsetWidth
  const height = menu.offsetHeight
  const gap = 10
  let nextLeft = rect.left
  if (nextLeft + width > window.innerWidth - 8) {
    nextLeft = Math.max(8, window.innerWidth - 8 - width)
  }

  const spaceBelow = window.innerHeight - rect.bottom
  const above = spaceBelow < height + gap + 8 && rect.top > height + gap + 8
  placement.value = above ? 'above' : 'below'
  top.value = above ? rect.top - height - gap : rect.bottom + gap
  left.value = nextLeft
  caret.value = rect.left + rect.width / 2 - nextLeft
}

function close() {
  if (openMenuId.value === props.menuId) openMenuId.value = null
}

async function toggle() {
  if (open.value) {
    close()
    return
  }
  openMenuId.value = props.menuId
  await nextTick()
  place()
}

function onPointerDown(event) {
  const target = event.target
  if (!(target instanceof Node)) return
  if (buttonEl.value?.contains(target) || menuEl.value?.contains(target)) return
  close()
}

function onKey(event) {
  if (event.key === 'Escape') close()
}

function choose(item) {
  if (item.disabled) return
  close()
  item.onSelect?.()
}

function listen(isOpen) {
  if (isOpen) {
    document.addEventListener('pointerdown', onPointerDown, true)
    window.addEventListener('scroll', close, true)
    window.addEventListener('resize', close)
    window.addEventListener('keydown', onKey)
    return
  }
  document.removeEventListener('pointerdown', onPointerDown, true)
  window.removeEventListener('scroll', close, true)
  window.removeEventListener('resize', close)
  window.removeEventListener('keydown', onKey)
}

watch(open, listen)

onBeforeUnmount(() => {
  listen(false)
  close()
})
</script>

<template>
  <div v-if="visibleItems.length" class="relative shrink-0" @click.stop>
    <button
      ref="buttonEl"
      type="button"
      class="row-actions-trigger"
      :aria-expanded="open"
      aria-haspopup="menu"
      :aria-label="`Actions for ${label}`"
      @click="toggle"
    >
      Actions
      <ChevronDown :size="12" :class="open ? 'rotate-180' : ''" class="transition-transform duration-150" />
    </button>

    <Teleport to="body">
      <div
        v-if="open"
        ref="menuEl"
        class="row-action-menu dropdown-card"
        :data-placement="placement"
        role="menu"
        :aria-label="`Actions for ${label}`"
        :style="{ top: `${top}px`, left: `${left}px`, '--caret-x': `${caret}px` }"
        @click.stop
      >
        <button
          v-for="item in visibleItems"
          :key="item.key || item.label"
          type="button"
          class="topbar-menu-item"
          :class="{
            'text-danger': item.danger,
            'cursor-not-allowed opacity-50': item.disabled,
          }"
          role="menuitem"
          :disabled="item.disabled"
          @click="choose(item)"
        >
          <component :is="item.icon" v-if="item.icon" :size="14" aria-hidden="true" />
          <span>{{ item.label }}</span>
        </button>
      </div>
    </Teleport>
  </div>
</template>
