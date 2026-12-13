<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { relaunch } from "@tauri-apps/plugin-process";

const props = defineProps<{ appId?: string }>();
const appKey = props.appId || "centre-manager";

type UpdateInfo = {
  update_available?: boolean;
  required?: boolean;
  latest_version?: string;
  current_version?: string;
  max_skips?: number;
  title?: string;
  notes?: string;
  download_url?: string;
  installer_ready?: boolean;
  silent_install_ready?: boolean;
  silent_endpoint?: string;
  note?: string;
  policy?: { soft?: boolean; hard?: boolean; defer_allowed?: boolean };
};

const info = ref<UpdateInfo | null>(null);
const open = ref(false);
const busy = ref(false);
const installing = ref(false);
const progressLabel = ref("");
const installError = ref("");

const skipStorageKey = computed(() => {
  const latest = info.value?.latest_version || "unknown";
  return `cbt_upd_skips:${appKey}:${latest}`;
});

const skipsUsed = computed(() => {
  const n = Number(localStorage.getItem(skipStorageKey.value) || "0");
  return Number.isFinite(n) && n > 0 ? n : 0;
});

const maxSkips = computed(() => Number(info.value?.max_skips ?? 3));
const skipsRemaining = computed(() => Math.max(0, maxSkips.value - skipsUsed.value));

const mustUpdate = computed(() => {
  if (!info.value?.update_available) return false;
  if (info.value.required) return true;
  return skipsRemaining.value <= 0;
});

const canSilent = computed(
  () => !!info.value?.silent_install_ready && !!info.value?.silent_endpoint,
);

const headline = computed(() => (mustUpdate.value ? "Update required" : "Update available"));

async function check() {
  busy.value = true;
  installError.value = "";
  try {
    const payload = await invoke<UpdateInfo>("check_desktop_update");
    info.value = payload || null;
    open.value = !!payload?.update_available;
  } catch {
    open.value = false;
  } finally {
    busy.value = false;
  }
}

function later() {
  if (mustUpdate.value) return;
  localStorage.setItem(skipStorageKey.value, String(skipsUsed.value + 1));
  open.value = false;
}

async function downloadManual() {
  const url = String(info.value?.download_url || "").trim();
  if (!url) return;
  try {
    await openUrl(url);
  } catch {
    window.open(url, "_blank");
  }
}

async function installSilent() {
  const endpoint = String(info.value?.silent_endpoint || "").trim();
  if (!endpoint) {
    installError.value = "Silent install is not configured for this release.";
    return;
  }
  installing.value = true;
  installError.value = "";
  progressLabel.value = "Downloading update…";
  try {
    const result = await invoke<{
      installed?: boolean;
      version?: string;
      reason?: string;
      relaunch_needed?: boolean;
    }>("silent_update_install", { endpoint });
    if (!result?.installed) {
      installError.value =
        result?.reason === "no_update"
          ? "No signed installer is available yet for this version."
          : "Update could not be installed.";
      return;
    }
    progressLabel.value = `Installed ${result.version || ""}. Restarting…`;
    await relaunch();
  } catch (e) {
    installError.value = String(e);
    progressLabel.value = "";
  } finally {
    installing.value = false;
  }
}

onMounted(() => {
  void check();
});

defineExpose({ check });
</script>

<template>
  <div v-if="open" class="upd-root" :class="{ blocked: mustUpdate }">
    <div class="upd-card" role="dialog" aria-modal="true">
      <p class="upd-kicker">{{ headline }}</p>
      <h2>{{ info?.title || "CBT Centre Manager" }}</h2>
      <p class="upd-versions">
        You have <strong>{{ info?.current_version }}</strong>
        · latest is <strong>{{ info?.latest_version }}</strong>
      </p>
      <p v-if="info?.notes" class="upd-notes">{{ info.notes }}</p>
      <p v-if="mustUpdate && !info?.required" class="upd-notes">
        Soft updates can be postponed {{ maxSkips }} times. No postponements left for this version.
      </p>
      <p v-else-if="info?.policy?.defer_allowed && !mustUpdate" class="upd-notes">
        You can postpone {{ skipsRemaining }} more time(s) for this version.
      </p>
      <p v-if="progressLabel" class="upd-notes">{{ progressLabel }}</p>
      <p v-if="installError" class="upd-error">{{ installError }}</p>
      <div class="upd-actions">
        <button
          v-if="canSilent"
          type="button"
          class="btn btn-primary"
          :disabled="installing"
          @click="installSilent"
        >
          {{ installing ? "Installing…" : "Install update" }}
        </button>
        <button
          v-if="info?.download_url"
          type="button"
          class="btn"
          :disabled="installing"
          @click="downloadManual"
        >
          Download installer
        </button>
        <button
          v-if="!mustUpdate"
          type="button"
          class="btn"
          :disabled="installing"
          @click="later"
        >
          Later
        </button>
        <button
          v-if="mustUpdate && !canSilent && !info?.download_url"
          type="button"
          class="btn"
          disabled
        >
          Ask ICT for the installer
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.upd-root {
  position: fixed;
  inset: 0;
  z-index: 80;
  display: grid;
  place-items: center;
  padding: 1.25rem;
  background: rgba(15, 23, 42, 0.35);
  pointer-events: auto;
}
.upd-root:not(.blocked) {
  background: rgba(15, 23, 42, 0.22);
  place-items: end center;
  padding-bottom: 1.5rem;
}
.upd-root:not(.blocked) .upd-card {
  max-width: 420px;
}
.upd-card {
  width: min(520px, 100%);
  border-radius: 14px;
  border: 1px solid var(--line, #e2e8f0);
  background: var(--panel, #fff);
  box-shadow: 0 18px 50px rgba(15, 23, 42, 0.18);
  padding: 1.15rem 1.25rem 1.2rem;
}
.upd-kicker {
  margin: 0;
  font-size: 0.72rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--faint, #64748b);
}
.upd-card h2 {
  margin: 0.35rem 0 0.5rem;
  font-size: 1.15rem;
  letter-spacing: -0.02em;
}
.upd-versions,
.upd-notes {
  margin: 0.35rem 0 0;
  font-size: 0.88rem;
  color: var(--ink, #0f172a);
  line-height: 1.45;
}
.upd-error {
  margin: 0.45rem 0 0;
  font-size: 0.85rem;
  color: #b91c1c;
}
.upd-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin-top: 1rem;
}
</style>
