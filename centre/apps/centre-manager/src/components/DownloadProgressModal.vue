<script setup lang="ts">
import { computed, type Component } from "vue";
import { CloudDownload, X } from "@lucide/vue";

const props = withDefaults(
  defineProps<{
    open: boolean;
    progress: number;
    label: string;
    detail?: string;
    done?: boolean;
    failed?: boolean;
    workingTitle?: string;
    doneTitle?: string;
    failedTitle?: string;
    icon?: Component;
  }>(),
  {
    workingTitle: "Downloading exams",
    doneTitle: "Download complete",
    failedTitle: "Download failed",
  },
);

const emit = defineEmits<{
  close: [];
}>();

const pct = computed(() => Math.max(0, Math.min(100, Math.round(props.progress))));
const barStyle = computed(() => ({ width: `${pct.value}%` }));
const title = computed(() =>
  props.failed ? props.failedTitle : props.done ? props.doneTitle : props.workingTitle,
);
const Icon = computed(() => props.icon || CloudDownload);

function onBackdrop(e: MouseEvent) {
  if (e.target !== e.currentTarget) return;
  if (props.done || props.failed) emit("close");
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="dl-root"
      role="presentation"
      @mousedown="onBackdrop"
    >
      <article
        class="dl-panel"
        role="dialog"
        aria-modal="true"
        aria-labelledby="download-progress-title"
        :aria-busy="!(done || failed)"
      >
        <header class="dl-head">
          <div class="dl-title-row">
            <span class="dl-icon" aria-hidden="true">
              <component :is="Icon" :size="18" />
            </span>
            <h2 id="download-progress-title">{{ title }}</h2>
          </div>
          <button
            v-if="done || failed"
            type="button"
            class="dl-close"
            aria-label="Close"
            @click="emit('close')"
          >
            <X :size="18" aria-hidden="true" />
          </button>
        </header>

        <p class="dl-label">{{ label }}</p>
        <p v-if="detail" class="dl-detail">{{ detail }}</p>

        <div
          class="dl-track"
          role="progressbar"
          :aria-valuemin="0"
          :aria-valuemax="100"
          :aria-valuenow="pct"
          :aria-valuetext="`${pct}%`"
        >
          <div
            class="dl-fill"
            :class="{ 'is-indeterminate': !done && !failed && progress < 8, 'is-done': done, 'is-failed': failed }"
            :style="barStyle"
          />
        </div>
        <div class="dl-meta">
          <span>{{ pct }}%</span>
          <button
            v-if="done || failed"
            type="button"
            class="btn btn-primary"
            @click="emit('close')"
          >
            Close
          </button>
        </div>
      </article>
    </div>
  </Teleport>
</template>

<style scoped>
.dl-root {
  position: fixed;
  inset: 0;
  z-index: 95;
  display: grid;
  place-items: center;
  padding: 1.25rem;
  background: color-mix(in srgb, var(--ink) 42%, transparent);
  backdrop-filter: blur(2px);
}

.dl-panel {
  width: min(26rem, 100%);
  padding: 1.2rem 1.25rem 1.25rem;
  border: 1px solid var(--line);
  border-radius: calc(var(--radius) + 2px);
  background: var(--panel);
  box-shadow:
    0 24px 48px color-mix(in srgb, var(--ink) 18%, transparent),
    var(--shadow);
}

.dl-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 0.75rem;
}

.dl-title-row {
  display: flex;
  align-items: center;
  gap: 0.65rem;
  min-width: 0;
}

.dl-icon {
  display: grid;
  place-items: center;
  width: 2.1rem;
  height: 2.1rem;
  border-radius: var(--radius-sm);
  background: color-mix(in srgb, var(--azure-50) 85%, white);
  color: var(--azure-600);
  flex: none;
}

.dl-head h2 {
  margin: 0;
  font-size: 1.08rem;
  letter-spacing: -0.02em;
}

.dl-close {
  flex: none;
  display: grid;
  place-items: center;
  width: 2rem;
  height: 2rem;
  margin: -0.2rem -0.25rem 0 0;
  border: 0;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--muted);
  cursor: pointer;
}

.dl-close:hover {
  background: color-mix(in srgb, var(--ink) 6%, transparent);
  color: var(--ink);
}

.dl-label {
  margin: 0.85rem 0 0;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--ink);
}

.dl-detail {
  margin: 0.3rem 0 0;
  font-size: 0.82rem;
  color: var(--muted);
  line-height: 1.45;
}

.dl-track {
  margin-top: 1rem;
  height: 0.55rem;
  border-radius: 999px;
  background: color-mix(in srgb, var(--line) 80%, white);
  overflow: hidden;
}

.dl-fill {
  height: 100%;
  border-radius: inherit;
  background: linear-gradient(90deg, var(--azure-500), var(--azure-600));
  transition: width 280ms ease;
}

.dl-fill.is-done {
  background: linear-gradient(90deg, var(--ok), color-mix(in srgb, var(--ok) 75%, var(--azure-600)));
}

.dl-fill.is-failed {
  background: var(--bad);
}

.dl-fill.is-indeterminate {
  width: 28% !important;
  animation: dl-slide 1.1s ease-in-out infinite;
}

.dl-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  margin-top: 0.7rem;
  font-size: 0.78rem;
  font-variant-numeric: tabular-nums;
  color: var(--muted);
}

@keyframes dl-slide {
  0% {
    transform: translateX(-120%);
  }
  100% {
    transform: translateX(360%);
  }
}

@media (prefers-reduced-motion: reduce) {
  .dl-fill {
    transition: none;
  }

  .dl-fill.is-indeterminate {
    animation: none;
    width: 40% !important;
  }
}
</style>
