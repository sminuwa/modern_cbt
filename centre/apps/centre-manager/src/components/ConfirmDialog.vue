<script setup lang="ts">
import { onMounted, onUnmounted } from "vue";
import { X } from "@lucide/vue";

const props = defineProps<{
  title: string;
  message: string;
  confirmLabel?: string;
  cancelLabel?: string;
  busy?: boolean;
  danger?: boolean;
  promptLabel?: string;
  promptValue?: string | number;
  promptType?: "text" | "number";
  promptPlaceholder?: string;
}>();

const emit = defineEmits<{
  confirm: [];
  cancel: [];
  "update:promptValue": [value: string];
}>();

function close() {
  if (!props.busy) emit("cancel");
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") close();
}

function onBackdrop(e: MouseEvent) {
  if (e.target === e.currentTarget) close();
}

onMounted(() => {
  window.addEventListener("keydown", onKeydown);
});

onUnmounted(() => {
  window.removeEventListener("keydown", onKeydown);
});
</script>

<template>
  <Teleport to="body">
    <div class="confirm-root" role="presentation" @mousedown="onBackdrop">
      <article
        class="confirm-panel"
        role="dialog"
        aria-modal="true"
        aria-labelledby="confirm-dialog-title"
      >
        <header class="confirm-head">
          <h2 id="confirm-dialog-title">{{ title }}</h2>
          <button
            type="button"
            class="confirm-close"
            aria-label="Close"
            :disabled="busy"
            @click="close"
          >
            <X :size="18" aria-hidden="true" />
          </button>
        </header>
        <p class="confirm-message">{{ message }}</p>
        <label v-if="promptLabel" class="confirm-prompt">
          <span>{{ promptLabel }}</span>
          <input
            class="control"
            :type="promptType || 'text'"
            :value="promptValue ?? ''"
            :placeholder="promptPlaceholder"
            :disabled="busy"
            @input="emit('update:promptValue', ($event.target as HTMLInputElement).value)"
          />
        </label>
        <div class="confirm-actions">
          <button type="button" class="btn" :disabled="busy" @click="close">
            {{ cancelLabel || "Cancel" }}
          </button>
          <button
            type="button"
            class="btn"
            :class="danger ? 'btn-danger' : 'btn-primary'"
            :disabled="busy"
            @click="emit('confirm')"
          >
            {{ busy ? "Working…" : confirmLabel || "Confirm" }}
          </button>
        </div>
      </article>
    </div>
  </Teleport>
</template>

<style scoped>
.confirm-root {
  position: fixed;
  inset: 0;
  z-index: 90;
  display: grid;
  place-items: center;
  padding: 1.25rem;
  background: color-mix(in srgb, var(--ink) 42%, transparent);
  backdrop-filter: blur(2px);
}

.confirm-panel {
  width: min(24rem, 100%);
  padding: 1.2rem 1.25rem 1.25rem;
  border: 1px solid var(--line);
  border-radius: calc(var(--radius) + 2px);
  background: var(--panel);
  box-shadow:
    0 24px 48px color-mix(in srgb, var(--ink) 18%, transparent),
    var(--shadow);
}

.confirm-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 0.75rem;
}

.confirm-head h2 {
  margin: 0;
  font-size: 1.08rem;
  letter-spacing: -0.02em;
}

.confirm-close {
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

.confirm-close:hover:not(:disabled) {
  background: color-mix(in srgb, var(--ink) 6%, transparent);
  color: var(--ink);
}

.confirm-close:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.confirm-message {
  margin: 0.65rem 0 0;
  color: var(--muted);
  font-size: 0.9rem;
  line-height: 1.45;
}

.confirm-prompt {
  display: grid;
  gap: 0.35rem;
  margin-top: 0.9rem;
  font-size: 0.86rem;
  color: var(--ink);
}

.confirm-prompt .control {
  width: 100%;
}

.confirm-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 0.5rem;
  margin-top: 1.15rem;
}
</style>
