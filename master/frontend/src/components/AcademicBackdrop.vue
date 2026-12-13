<script setup>
import { onBeforeUnmount, onMounted, ref } from 'vue'

const reduceMotion = ref(false)
const paused = ref(false)

let motionQuery
let onMotionChange
let onVisibility

onMounted(() => {
  motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)')
  reduceMotion.value = motionQuery.matches
  onMotionChange = (event) => {
    reduceMotion.value = event.matches
  }
  motionQuery.addEventListener('change', onMotionChange)

  onVisibility = () => {
    paused.value = document.visibilityState === 'hidden'
  }
  onVisibility()
  document.addEventListener('visibilitychange', onVisibility)
})

onBeforeUnmount(() => {
  if (motionQuery && onMotionChange) motionQuery.removeEventListener('change', onMotionChange)
  if (onVisibility) document.removeEventListener('visibilitychange', onVisibility)
})
</script>

<template>
  <div
    class="academic-backdrop"
    aria-hidden="true"
    :class="{ 'is-reduced': reduceMotion, 'is-paused': paused }"
  >
    <div class="academic-stage">
      <div class="academic-grid" />
      <div class="academic-dots" />
    </div>
    <div class="academic-wash" />
  </div>
</template>
