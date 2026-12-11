<script setup lang="ts">
import { onMounted, onUnmounted } from "vue";
import { KeyRound, X } from "@lucide/vue";

const props = defineProps<{
  title: string;
  subtitle: string;
  form: {
    master_base_url: string;
    centre_client_id: string;
    centre_client_secret: string;
    has_client_secret: boolean;
  };
  busy: boolean;
  notice: string;
  canCancel: boolean;
}>();

const emit = defineEmits<{
  save: [];
  cancel: [];
}>();

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape" && props.canCancel && !props.busy) {
    emit("cancel");
  }
}

function onBackdrop(e: MouseEvent) {
  if (e.target === e.currentTarget && props.canCancel && !props.busy) {
    emit("cancel");
  }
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
    <div class="link-modal-root" role="presentation" @mousedown="onBackdrop">
      <article
        class="link-panel"
        role="dialog"
        aria-modal="true"
        aria-labelledby="link-modal-title"
      >
        <header class="link-head">
          <div class="link-head-text">
            <h2 id="link-modal-title">{{ title }}</h2>
            <p>{{ subtitle }}</p>
          </div>
          <button
            v-if="canCancel"
            type="button"
            class="link-close"
            aria-label="Close"
            :disabled="busy"
            @click="emit('cancel')"
          >
            <X :size="18" aria-hidden="true" />
          </button>
        </header>
        <div class="link-fields">
          <label>
            Cloud URL
            <input v-model="form.master_base_url" placeholder="http://127.0.0.1:8001" />
          </label>
          <label>
            Client ID
            <input v-model="form.centre_client_id" placeholder="ctr_…" autocomplete="off" />
          </label>
          <label>
            Client secret
            <input
              v-model="form.centre_client_secret"
              type="password"
              :placeholder="
                form.has_client_secret
                  ? 'Leave blank to keep the saved secret'
                  : 'Paste secret from Cloud'
              "
              autocomplete="new-password"
            />
          </label>
        </div>
        <p class="link-tip">College name, venue, and location come from Cloud after linking.</p>
        <div class="link-actions">
          <button
            type="button"
            class="btn btn-primary"
            :disabled="
              busy ||
              !form.master_base_url.trim() ||
              !form.centre_client_id.trim() ||
              (!form.centre_client_secret.trim() && !form.has_client_secret)
            "
            @click="emit('save')"
          >
            <KeyRound :size="15" aria-hidden="true" />
            {{ busy ? "Linking…" : "Save & link" }}
          </button>
          <button
            v-if="canCancel"
            type="button"
            class="btn"
            :disabled="busy"
            @click="emit('cancel')"
          >
            Cancel
          </button>
        </div>
        <p v-if="notice" class="link-ok">{{ notice }}</p>
      </article>
    </div>
  </Teleport>
</template>

<style scoped>
.link-modal-root {
  position: fixed;
  inset: 0;
  z-index: 80;
  display: grid;
  place-items: center;
  padding: 1.25rem;
  background: color-mix(in srgb, var(--ink) 42%, transparent);
  backdrop-filter: blur(2px);
}

.link-panel {
  width: min(28rem, 100%);
  max-height: min(90vh, 40rem);
  overflow: auto;
  padding: 1.25rem 1.3rem 1.35rem;
  border: 1px solid var(--line);
  border-radius: calc(var(--radius) + 2px);
  background: var(--panel);
  box-shadow:
    0 24px 48px color-mix(in srgb, var(--ink) 18%, transparent),
    var(--shadow);
}

.link-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 0.75rem;
}

.link-head-text {
  min-width: 0;
}

.link-head h2 {
  margin: 0;
  font-size: 1.12rem;
  letter-spacing: -0.02em;
}

.link-head p {
  margin: 0.35rem 0 0;
  color: var(--muted);
  font-size: 0.86rem;
  line-height: 1.45;
}

.link-close {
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

.link-close:hover:not(:disabled) {
  background: color-mix(in srgb, var(--ink) 6%, transparent);
  color: var(--ink);
}

.link-close:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.link-fields {
  display: grid;
  gap: 0.7rem;
  margin-top: 1.05rem;
}

.link-fields label {
  display: grid;
  gap: 0.3rem;
  font-size: 0.76rem;
  font-weight: 600;
  color: var(--muted);
}

.link-fields input {
  appearance: none;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-sm);
  padding: 0.55rem 0.7rem;
  font: inherit;
  color: var(--ink);
  background: var(--panel);
}

.link-tip {
  margin: 0.75rem 0 0;
  font-size: 0.8rem;
  color: var(--faint);
}

.link-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin-top: 1rem;
}

.link-ok {
  margin: 0.7rem 0 0;
  color: var(--ok);
  font-size: 0.86rem;
  font-weight: 600;
}
</style>
