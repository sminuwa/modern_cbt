<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import {
  Archive,
  CalendarDays,
  Check,
  CheckCircle2,
  ChevronLeft,
  ChevronRight,
  CloudDownload,
  CloudUpload,
  Copy,
  Info,
  KeyRound,
  LayoutDashboard,
  MapPin,
  Monitor,
  EllipsisVertical,
  RotateCcw,
  ScrollText,
  Search,
  Server,
  Settings,
  ShieldAlert,
  Wifi,
} from "@lucide/vue";
import ConfirmDialog from "./components/ConfirmDialog.vue";
import DownloadProgressModal from "./components/DownloadProgressModal.vue";
import LinkCentrePanel from "./components/LinkCentrePanel.vue";

type NavId =
  | "overview"
  | "runtime"
  | "workstations"
  | "exams"
  | "hardware"
  | "logs"
  | "backup";

const nav: {
  id: NavId;
  label: string;
  icon: typeof LayoutDashboard;
  soon?: boolean;
  blurb: string;
}[] = [
  {
    id: "overview",
    label: "Overview",
    icon: LayoutDashboard,
    blurb: "Centre readiness at a glance — service, examinations, and candidate PCs.",
  },
  {
    id: "runtime",
    label: "Server & network",
    icon: Server,
    blurb: "Is the exam service running, and how do candidate PCs join?",
  },
  {
    id: "exams",
    label: "Examinations",
    icon: CalendarDays,
    blurb: "Download examinations, manage readiness, and run the candidate roster.",
  },
  {
    id: "workstations",
    label: "Candidate PCs",
    icon: Monitor,
    blurb: "Which candidate computers are online right now?",
  },
  {
    id: "hardware",
    label: "Settings",
    icon: Settings,
    blurb: "Centre preferences, cameras, and exam devices.",
  },
  {
    id: "logs",
    label: "Activity log",
    icon: ScrollText,
    soon: true,
    blurb: "Coming later.",
  },
  {
    id: "backup",
    label: "Backup",
    icon: Archive,
    soon: true,
    blurb: "Coming later.",
  },
];

const active = ref<NavId>("overview");
const appInfo = ref<Record<string, unknown> | null>(null);
const endpoints = ref<{ base_url: string; admin_token_configured: boolean } | null>(null);
const health = ref<string>("—");
const status = ref<Record<string, unknown> | null>(null);
const ready = ref<Record<string, unknown> | null>(null);
const admin = ref<Record<string, unknown> | null>(null);
const error = ref("");
const refreshing = ref(false);
const restartBusy = ref(false);
const restartNotice = ref("");
const showRestartConfirm = ref(false);
const showRuntimeProgress = ref(false);
const runtimeProgress = ref(0);
const runtimeProgressLabel = ref("");
const runtimeProgressDetail = ref("");
const runtimeProgressDone = ref(false);
const runtimeProgressFailed = ref(false);
const runtimeProgressMode = ref<"start" | "restart">("start");
let runtimeProgressTimer: ReturnType<typeof setInterval> | null = null;
const showAdvanced = ref(false);
const showIctTools = ref(false);
const showClearLoginConfirm = ref(false);
const showDownloadOverrideConfirm = ref(false);
const showCandidateActionConfirm = ref(false);
const candidateActionBusy = ref(false);
const candidateActionMenuKey = ref("");
const candidateActionTarget = ref<Record<string, unknown> | null>(null);
const candidateActionKind = ref<"end" | "restart" | "adjust_time" | "unlock" | "start" | "">("");
const candidateActionMinutes = ref("15");
const showDownloadProgress = ref(false);
const downloadProgress = ref(0);
const downloadProgressLabel = ref("Starting…");
const downloadProgressDetail = ref("");
const downloadProgressDone = ref(false);
const downloadProgressFailed = ref(false);
let downloadProgressTimer: ReturnType<typeof setInterval> | null = null;
const examRosters = ref<Record<string, Array<Record<string, unknown>>>>({});
const selectedExamId = ref("");
const examsTab = ref<"downloaded" | "tosend">("downloaded");
const rosterSearch = ref("");
const toSendSearch = ref("");
const rosterPage = ref(1);
const rosterPerPage = 20;
const toSendPage = ref(1);
const networkBusy = ref(false);
const networkNotice = ref("");
const interfaces = ref<Array<Record<string, unknown>>>([]);
const diagnostics = ref<Record<string, unknown> | null>(null);
const discovery = ref<Record<string, unknown> | null>(null);
const firewall = ref<Record<string, unknown> | null>(null);
const validation = ref<Record<string, unknown> | null>(null);
const appliedPlan = ref<Record<string, unknown> | null>(null);
const confirmApply = ref(false);
const syncBusy = ref(false);
const syncNotice = ref("");
const syncStatus = ref<Record<string, unknown> | null>(null);
const syncPackages = ref<Array<Record<string, unknown>>>([]);
const syncOutbound = ref<Array<Record<string, unknown>>>([]);
const syncHistory = ref<Array<Record<string, unknown>>>([]);
const showLinkForm = ref(false);
const linkBusy = ref(false);
const linkNotice = ref("");
const linkForm = ref({
  master_base_url: "http://127.0.0.1:8001",
  centre_client_id: "",
  centre_client_secret: "",
  has_client_secret: false,
});
const opsOverview = ref<Record<string, unknown> | null>(null);
const exams = ref<Array<Record<string, unknown>>>([]);
const workstations = ref<Array<Record<string, unknown>>>([]);
const hardware = ref<Array<Record<string, unknown>>>([]);
const attendanceCameraEnabled = ref(true);
const settingsBusy = ref(false);
const settingsNotice = ref("");
const opsBusy = ref(false);
const opsNotice = ref("");
const hwForm = ref({
  kind: "webcam",
  manufacturer: "",
  model: "",
  driver_version: "",
});
let opsWs: WebSocket | null = null;
const intent = ref({
  interface: "",
  mode: "dhcp",
  ipv4: "",
  netmask: "255.255.255.0",
  gateway: "",
  dns: "",
  api_host: "0.0.0.0",
  api_port: 9080,
  hostname: "",
  confirm: false,
});
let timer: ReturnType<typeof setInterval> | null = null;

const activeNav = computed(() => nav.find((n) => n.id === active.value) ?? nav[0]);
const runtimeOk = computed(() => health.value === "ok");
const dbOk = computed(() => {
  const d = (ready.value?.database ?? admin.value?.database) as { ok?: boolean } | undefined;
  return d?.ok === true;
});

const processMode = computed(() => {
  const value = admin.value?.process_mode ?? "—";
  return String(value);
});

const uptimeLabel = computed(() => {
  const secs = Number(admin.value?.uptime_secs ?? status.value?.uptime_secs);
  if (!Number.isFinite(secs) || secs < 0) return "—";
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = Math.floor(secs % 60);
  if (h > 0) return `${h}h ${m}m`;
  if (m > 0) return `${m}m ${s}s`;
  return `${s}s`;
});

const paths = computed(() => {
  const raw =
    (diagnostics.value?.paths as Record<string, any> | undefined) ||
    (syncStatus.value?.paths as Record<string, any> | undefined) ||
    null;
  return raw;
});

const studentIp = computed(
  () => paths.value?.cbt_lan?.ipv4 || paths.value?.advertised_api_host || "—",
);
const internetIp = computed(() => paths.value?.internet?.ipv4 || "—");
const syncConfigured = computed(
  () => (syncStatus.value?.engine as Record<string, unknown> | undefined)?.configured === true,
);
const cloudCentre = computed(() => {
  const c = syncStatus.value?.cloud_centre;
  return c && typeof c === "object" ? (c as Record<string, unknown>) : null;
});
const cloudServer = computed(() => {
  const s = syncStatus.value?.cloud_server;
  return s && typeof s === "object" ? (s as Record<string, unknown>) : null;
});
const localCentreName = computed(() => {
  const fromMaster = String(cloudCentre.value?.name || "").trim();
  if (fromMaster) return fromMaster;
  return String(syncStatus.value?.local_centre_name || "").trim() || null;
});
const masterOnline = computed(() => {
  const flag = syncStatus.value?.internet_reachable;
  if (flag === true || flag === "true" || flag === 1) return true;
  // Strong signal: Runtime already resolved the Cloud centre identity.
  return cloudCentre.value != null;
});
const collegeName = computed(() => {
  const c = cloudCentre.value;
  if (!c) return null;
  return String(c.college_name || "").trim() || null;
});
const collegeCode = computed(() => {
  const c = cloudCentre.value;
  if (!c) return null;
  return String(c.college_code || "").trim() || null;
});
const venueName = computed(() => {
  const c = cloudCentre.value;
  if (!c) return null;
  return String(c.name || "").trim() || null;
});
const cloudCentreLabel = computed(() => {
  const college = collegeName.value;
  const collegeCd = collegeCode.value;
  const venue = venueName.value;
  const code = String(cloudCentre.value?.code || "").trim();
  if (college && collegeCd) return `${collegeCd} — ${college}`;
  if (college) return college;
  if (code && venue) return `${code} — ${venue}`;
  return venue || code || null;
});
const cloudIdentityUnconfirmed = computed(
  () => syncConfigured.value && masterOnline.value && !cloudCentre.value,
);
const centreLocation = computed(() => {
  const c = cloudCentre.value;
  if (!c) return null;
  const parts = [c.address, c.city, c.country]
    .map((v) => String(v || "").trim())
    .filter(Boolean);
  return parts.length ? parts.join(", ") : null;
});
const centreType = computed(() => {
  const c = cloudCentre.value;
  if (!c) return null;
  return String(c.type || c.centre_type || "").trim() || null;
});
const centreCapacity = computed(() => {
  const raw = cloudCentre.value?.capacity;
  const n = Number(raw);
  return Number.isFinite(n) && n > 0 ? n : null;
});
/** Always show the right centre panel (details when linked, setup when not). */
const showCentreRail = computed(() => true);
const centreLinked = computed(() => syncConfigured.value);
const showLinkPanel = computed(
  () =>
    (!centreLinked.value || showLinkForm.value) &&
    ["overview", "runtime", "exams"].includes(active.value),
);
const linkPanelTitle = computed(() =>
  centreLinked.value ? "Update Cloud login" : "Link this centre to Cloud",
);
const linkPanelSubtitle = computed(() =>
  centreLinked.value
    ? "Paste new credentials if ICT rotates the Cloud login."
    : "Paste the client ID and secret from Cloud. Examinations stay locked until this is done.",
);
const homeHeadline = computed(() => {
  if (!centreLinked.value) return "Link to Cloud to unlock exams";
  if (centreReady.value) return "Centre is ready";
  return "Finish setup before exam day";
});
const homeSupport = computed(() => {
  if (!centreLinked.value) {
    return "Open Link to Cloud, paste the login, then download exams when Cloud is online.";
  }
  if (centreReady.value) {
    return "Exam service is up. Download papers — they are ready for candidates right away.";
  }
  return "Confirm the exam service and centre network are running.";
});
const networkHeadline = computed(() =>
  runtimeOk.value ? "Exam service running" : "Exam service stopped",
);
const networkSupport = computed(() => {
  if (!runtimeOk.value) return "Press Start to launch the exam service on this computer.";
  if (discovery.value) {
    return `Uptime ${uptimeLabel.value}. Candidate PCs join with the browser URL below.`;
  }
  return `Uptime ${uptimeLabel.value}. Closing Manager will not stop the exam service.`;
});
const readyExamCount = computed(
  () =>
    exams.value.filter(
      (e) => e.readiness === "ready" || e.readiness === "in_progress",
    ).length,
);
const examsHeadline = computed(() => {
  if (!masterOnline.value) return "Working offline";
  if (readyExamCount.value > 0) {
    return readyExamCount.value === 1
      ? "Exam ready for candidates"
      : `${readyExamCount.value} exams ready`;
  }
  if (exams.value.length) return "Examinations on this centre";
  return "Download exams from Cloud";
});
const examsSupport = computed(() => {
  if (!masterOnline.value) {
    return "Cloud is offline. Use exams and candidates already on this computer.";
  }
  if (cloudIdentityUnconfirmed.value) {
    return "Could not confirm which centre this is — check the Cloud login.";
  }
  if (exams.value.length) {
    return "Downloaded exams are ready automatically. Candidates can join from Candidate PCs.";
  }
  return "Press Download once. Papers become ready for candidates immediately.";
});
const selectedExam = computed(
  () => exams.value.find((e) => String(e.package_id) === selectedExamId.value) || null,
);
const selectedExamCandidatesAll = computed(() =>
  selectedExamId.value ? examRosters.value[selectedExamId.value] || [] : [],
);

function candidateSearchHaystack(row: Record<string, unknown>) {
  return [
    row.candidate_name,
    row.candidate_number,
    academicCode(row.programme) || row.programme,
    academicCode(row.level) || row.level,
    row.exam_title,
    row.status_label,
    row.status,
    row.entity_type,
  ]
    .map((v) => String(v || "").toLowerCase())
    .join(" ");
}

function matchesCandidateSearch(row: Record<string, unknown>, q: string) {
  const needle = q.trim().toLowerCase();
  if (!needle) return true;
  return needle
    .split(/\s+/)
    .filter(Boolean)
    .every((part) => candidateSearchHaystack(row).includes(part));
}

const selectedExamCandidates = computed(() =>
  selectedExamCandidatesAll.value.filter((row) =>
    matchesCandidateSearch(row, rosterSearch.value),
  ),
);
const selectedExamCandidateCount = computed(() => selectedExamCandidates.value.length);
const selectedExamCandidateTotal = computed(() => selectedExamCandidatesAll.value.length);
const rosterPageCount = computed(() =>
  Math.max(1, Math.ceil(selectedExamCandidateCount.value / rosterPerPage)),
);
const pagedExamCandidates = computed(() => {
  const start = (rosterPage.value - 1) * rosterPerPage;
  return selectedExamCandidates.value.slice(start, start + rosterPerPage);
});
const rosterPageLabel = computed(() => {
  const total = selectedExamCandidateCount.value;
  const all = selectedExamCandidateTotal.value;
  if (!all) return "0 candidates";
  if (!total) return `0 of ${all}`;
  const start = (rosterPage.value - 1) * rosterPerPage + 1;
  const end = Math.min(rosterPage.value * rosterPerPage, total);
  return rosterSearch.value.trim()
    ? `${start}–${end} of ${total} (filtered)`
    : `${start}–${end} of ${total}`;
});

function examTitleFor(packageId: unknown) {
  const id = String(packageId || "");
  const exam = exams.value.find((e) => String(e.package_id) === id);
  return exam ? String(exam.title || "Examination") : id ? `Exam ${id.slice(0, 8)}` : "Examination";
}

function rosterLookup(packageId: unknown, candidateNumber: unknown) {
  const roster = examRosters.value[String(packageId || "")] || [];
  const number = String(candidateNumber || "");
  return roster.find((row) => String(row.candidate_number || "") === number) || null;
}

function outboundStatusLabel(status: unknown) {
  switch (String(status || "")) {
    case "pending":
    case "in_flight":
      return "Waiting to send";
    case "dead":
      return "Failed";
    case "acked":
      return "Sent";
    default:
      return String(status || "Unknown");
  }
}

/** Prefer submission rows; ignore answer autosave spam in the To send list. */
function outboundKindRank(entityType: unknown) {
  switch (String(entityType || "")) {
    case "submission":
      return 3;
    case "attendance":
      return 2;
    case "answers":
      return 1;
    default:
      return 0;
  }
}

const toSendCandidatesAll = computed(() => {
  // One row per exam + candidate. Autosave "answers" events are not listed unless
  // there is no submission yet (should be rare); submissions are what staff expect.
  const best = new Map<string, Record<string, unknown>>();
  for (const event of syncOutbound.value) {
    const status = String(event.status || "");
    if (status === "acked") continue;
    const entityType = String(event.entity_type || "");
    // Mid-exam answer sync is internal; To send is for completed results.
    if (entityType === "answers") continue;
    const payload = (event.payload as Record<string, unknown> | undefined) || {};
    const candidateNumber = String(
      payload.candidate_number || payload.candidateNumber || "",
    ).trim();
    if (!candidateNumber) continue;
    const examId = String(payload.exam_id || payload.package_id || "");
    const key = `${examId}::${candidateNumber.toLowerCase()}`;
    const fromRoster = rosterLookup(examId, candidateNumber);
    const row = {
      event_id: event.event_id,
      entity_type: entityType,
      status,
      status_label:
        entityType === "submission"
          ? outboundStatusLabel(status)
          : entityType === "attendance"
            ? `Attendance · ${outboundStatusLabel(status)}`
            : outboundStatusLabel(status),
      attempts: event.attempts,
      last_error: event.last_error,
      exam_id: examId,
      exam_title: examTitleFor(examId),
      candidate_number: candidateNumber,
      candidate_name:
        payload.candidate_name ||
        fromRoster?.candidate_name ||
        "Candidate",
      programme: fromRoster?.programme || payload.programme || payload.programme_name || "",
      level: fromRoster?.level || payload.level || payload.level_name || "",
      updated_at: event.updated_at,
    };
    const prev = best.get(key);
    if (!prev) {
      best.set(key, row);
      continue;
    }
    const prevRank = outboundKindRank(prev.entity_type);
    const nextRank = outboundKindRank(entityType);
    if (
      nextRank > prevRank ||
      (nextRank === prevRank &&
        String(row.updated_at || "").localeCompare(String(prev.updated_at || "")) > 0)
    ) {
      best.set(key, row);
    }
  }
  return Array.from(best.values()).sort((a, b) =>
    String(b.updated_at || "").localeCompare(String(a.updated_at || "")),
  );
});

const pendingResultsOut = computed(
  () =>
    toSendCandidatesAll.value.filter((row) => String(row.entity_type) === "submission").length,
);

const toSendCandidates = computed(() =>
  toSendCandidatesAll.value.filter((row) => matchesCandidateSearch(row, toSendSearch.value)),
);
const toSendCount = computed(() => toSendCandidates.value.length);
const toSendTotal = computed(() => toSendCandidatesAll.value.length);
const toSendPageCount = computed(() =>
  Math.max(1, Math.ceil(toSendCount.value / rosterPerPage)),
);
const pagedToSendCandidates = computed(() => {
  const start = (toSendPage.value - 1) * rosterPerPage;
  return toSendCandidates.value.slice(start, start + rosterPerPage);
});
const toSendPageLabel = computed(() => {
  const total = toSendCount.value;
  const all = toSendTotal.value;
  if (!all) return "0 waiting";
  if (!total) return `0 of ${all}`;
  const start = (toSendPage.value - 1) * rosterPerPage + 1;
  const end = Math.min(toSendPage.value * rosterPerPage, total);
  return toSendSearch.value.trim()
    ? `${start}–${end} of ${total} (filtered)`
    : `${start}–${end} of ${total}`;
});

watch(selectedExamId, () => {
  rosterPage.value = 1;
  rosterSearch.value = "";
  candidateActionMenuKey.value = "";
});

function candidateRowKey(person: Record<string, unknown>) {
  return `${selectedExamId.value}:${String(person.candidate_number || "")}`;
}

/** Show programme/level codes only (strip legacy "CODE · Name" roster values). */
function academicCode(value: unknown) {
  const raw = String(value || "").trim();
  if (!raw) return "";
  const sep = raw.indexOf(" · ");
  return sep >= 0 ? raw.slice(0, sep).trim() : raw;
}

function attemptStatusOf(person: Record<string, unknown>) {
  return String(person.attempt_status || "").trim();
}

function isLiveAttempt(person: Record<string, unknown>) {
  const status = attemptStatusOf(person);
  return Boolean(person.locked) || status === "in_progress" || status === "locked";
}

function attemptStatusLabel(person: Record<string, unknown>) {
  const status = attemptStatusOf(person);
  if (!status) return "Not started";
  if (person.locked || status === "locked") return "Locked";
  if (status === "in_progress") {
    const extra = Number(person.extra_minutes || 0);
    return extra ? `In progress (+${extra}m)` : "In progress";
  }
  if (status === "submitted") return "Submitted";
  if (status === "ended") return "Ended";
  if (status === "not_started") return "Ready";
  return status.replaceAll("_", " ");
}

function canBeginAttempt(person: Record<string, unknown>) {
  const status = attemptStatusOf(person);
  return !status || status === "not_started" || status === "ended" || status === "submitted";
}

function canEndAttempt(person: Record<string, unknown>) {
  return isLiveAttempt(person);
}

function canRestartAttempt(person: Record<string, unknown>) {
  const status = attemptStatusOf(person);
  return Boolean(status) && status !== "not_started";
}

function canAdjustTime(person: Record<string, unknown>) {
  return isLiveAttempt(person);
}

function canUnlockSeat(person: Record<string, unknown>) {
  return true;
}

function toggleCandidateActions(person: Record<string, unknown>) {
  const key = candidateRowKey(person);
  candidateActionMenuKey.value = candidateActionMenuKey.value === key ? "" : key;
}

function closeCandidateActions() {
  candidateActionMenuKey.value = "";
}

function requestCandidateAction(
  person: Record<string, unknown>,
  kind: "end" | "restart" | "adjust_time" | "unlock" | "start",
) {
  candidateActionTarget.value = person;
  candidateActionKind.value = kind;
  candidateActionMinutes.value = "15";
  candidateActionMenuKey.value = "";
  showCandidateActionConfirm.value = true;
}

const candidateActionTitle = computed(() => {
  switch (candidateActionKind.value) {
    case "end":
      return "End this exam?";
    case "restart":
      return "Restart this exam?";
    case "adjust_time":
      return "Adjust exam time?";
    case "unlock":
      return "Unlock seat?";
    case "start":
      return "Begin attempt?";
    default:
      return "Confirm action";
  }
});

const candidateActionMessage = computed(() => {
  const person = candidateActionTarget.value;
  const name = String(person?.candidate_name || "this candidate");
  const number = String(person?.candidate_number || "");
  const who = number ? `${name} (${number})` : name;
  switch (candidateActionKind.value) {
    case "end":
      return `End the live attempt for ${who}. They will not be able to continue until you restart.`;
    case "restart":
      return `Clear the attempt for ${who} and let them start again from the beginning.`;
    case "adjust_time":
      return `Add or remove minutes for ${who}. Use a negative number to reduce time.`;
    case "unlock":
      return `Release the seat for ${who} so they can continue or rejoin after a PC issue.`;
    case "start":
      return `Mark ${who} as in progress on this centre. Use this when the candidate PC could not report the start.`;
    default:
      return "";
  }
});

const candidateActionConfirmLabel = computed(() => {
  switch (candidateActionKind.value) {
    case "end":
      return "End exam";
    case "restart":
      return "Restart exam";
    case "adjust_time":
      return "Adjust time";
    case "unlock":
      return "Unlock seat";
    case "start":
      return "Begin attempt";
    default:
      return "Confirm";
  }
});

async function confirmCandidateAction() {
  const person = candidateActionTarget.value;
  const examId = selectedExamId.value;
  const kind = candidateActionKind.value;
  if (!person || !examId || !kind) return;
  const candidateNumber = String(person.candidate_number || "").trim();
  if (!candidateNumber) return;

  let extraMinutes: number | undefined;
  if (kind === "adjust_time") {
    extraMinutes = Number(candidateActionMinutes.value);
    if (!Number.isFinite(extraMinutes) || extraMinutes === 0) {
      error.value = "Enter a non-zero number of minutes.";
      return;
    }
  }

  candidateActionBusy.value = true;
  error.value = "";
  try {
    if (kind === "start") {
      await invoke("exam_candidate_start", {
        examId,
        candidateNumber,
      });
      opsNotice.value = `Attempt started for ${candidateNumber}.`;
    } else {
      await invoke("exam_candidate_action", {
        examId,
        candidateNumber,
        action: kind,
        extraMinutes: kind === "adjust_time" ? extraMinutes : null,
        note: null,
      });
      const labels: Record<string, string> = {
        end: "Exam ended",
        restart: "Exam restarted",
        adjust_time: "Time adjusted",
        unlock: "Seat unlocked",
      };
      opsNotice.value = `${labels[kind] || "Updated"} for ${candidateNumber}.`;
    }
    showCandidateActionConfirm.value = false;
    candidateActionTarget.value = null;
    candidateActionKind.value = "";
    await loadExamRosters(exams.value);
  } catch (e) {
    error.value = String(e);
  } finally {
    candidateActionBusy.value = false;
  }
}

watch(rosterSearch, () => {
  rosterPage.value = 1;
});

watch(toSendSearch, () => {
  toSendPage.value = 1;
});

watch(rosterPageCount, (pages) => {
  if (rosterPage.value > pages) rosterPage.value = pages;
});

watch(toSendPageCount, (pages) => {
  if (toSendPage.value > pages) toSendPage.value = pages;
});

watch(examsTab, (tab) => {
  if (tab === "tosend") {
    toSendPage.value = 1;
    loadSync({ quiet: true }).catch(() => {});
  } else {
    rosterPage.value = 1;
  }
});
const inProgressExamCount = computed(
  () => exams.value.filter((e) => String(e.readiness || e.status) === "in_progress").length,
);

const downloadOverrideMessage = computed(() => {
  const count = exams.value.length;
  const base =
    count === 1
      ? "This centre already has an exam downloaded."
      : `This centre already has ${count} exams downloaded.`;
  const parts = [
    `${base} Download replaces the local set with whatever Cloud offers right now.`,
    "Examinations Cloud no longer offers will be removed from this centre.",
  ];
  if (inProgressExamCount.value > 0) {
    parts.push(
      `${inProgressExamCount.value} exam${inProgressExamCount.value === 1 ? " is" : "s are"} in progress and may be removed if Cloud no longer offers ${inProgressExamCount.value === 1 ? "it" : "them"}.`,
    );
  }
  if (toSendTotal.value > 0) {
    parts.push(
      `${toSendTotal.value} result${toSendTotal.value === 1 ? "" : "s"} still waiting to send will stay in To send.`,
    );
  }
  return parts.join(" ");
});
const joinManualUrl = computed(() => {
  const url = discovery.value?.manual_url;
  return url ? String(url) : "";
});
const joinSafetyCode = computed(() => {
  const beacon = discovery.value?.beacon as Record<string, unknown> | undefined;
  const code = beacon?.identity_fingerprint;
  return code ? String(code) : "";
});
const joinHallName = computed(() => {
  if (localCentreName.value) return localCentreName.value;
  const beacon = discovery.value?.beacon as Record<string, unknown> | undefined;
  const name = beacon?.centre_name;
  return name ? String(name) : "—";
});
const packageCount = computed(
  () => Number((syncStatus.value?.engine as Record<string, unknown> | undefined)?.packages ?? syncPackages.value.length),
);
const deadOut = computed(
  () => Number((syncStatus.value?.engine as Record<string, unknown> | undefined)?.outbound_dead ?? 0),
);

const centreReady = computed(() => runtimeOk.value && dbOk.value);
const onlinePcs = computed(
  () => Number(opsOverview.value?.online_workstations ?? workstations.value.filter((w) => w.status === "online").length),
);
const joinAddressSet = computed(() => studentIp.value !== "—" && String(studentIp.value).trim() !== "");
const networkReachable = computed(
  () => paths.value?.cbt_lan?.reachable === true || joinAddressSet.value,
);
const hallConfigured = computed(
  () => Boolean(localCentreName.value) || Boolean(discovery.value),
);

const readinessChecks = computed(() => [
  { id: "link", label: "Linked to Cloud", ok: centreLinked.value },
  { id: "service", label: "Exam service is running", ok: runtimeOk.value },
  { id: "network", label: "Network is reachable", ok: networkReachable.value },
  { id: "join", label: "Candidate join address set", ok: joinAddressSet.value },
  { id: "hall", label: "Centre configuration is valid", ok: hallConfigured.value && dbOk.value },
]);

function openCentreLink() {
  showLinkForm.value = true;
  loadCredentials({ force: true }).catch(() => {});
}

function openExamsOrLink() {
  if (!centreLinked.value) {
    openCentreLink();
    active.value = "overview";
    return;
  }
  selectNav("exams");
}

const greeting = computed(() => {
  const hour = new Date().getHours();
  if (hour < 12) return "Good morning";
  if (hour < 17) return "Good afternoon";
  return "Good evening";
});

const copyNotice = ref("");

async function copyText(value: string, okMessage: string) {
  const text = String(value || "").trim();
  if (!text || text === "—") return;
  try {
    await navigator.clipboard.writeText(text);
    copyNotice.value = okMessage;
    setTimeout(() => {
      copyNotice.value = "";
    }, 2000);
  } catch {
    copyNotice.value = "Could not copy — select the text manually";
  }
}

async function copyJoinAddress() {
  await copyText(String(studentIp.value || ""), "Join address copied");
}

async function copyJoinUrl() {
  await copyText(joinManualUrl.value, "Browser URL copied");
}

async function copySafetyCode() {
  await copyText(joinSafetyCode.value, "Safety code copied");
}

function readinessLabel(value: unknown) {
  switch (String(value || "")) {
    case "in_progress":
      return "In progress";
    case "ready":
      return "Ready";
    case "closed":
      return "Closed";
    case "blocked":
      return "Not ready";
    default:
      return String(value || "Unknown");
  }
}

function pretty(value: unknown) {
  if (value == null) return "—";
  if (typeof value === "string") return value;
  try {
    return JSON.stringify(value, null, 2);
  } catch {
    return String(value);
  }
}

function intentPayload() {
  return {
    interface: intent.value.interface,
    mode: intent.value.mode,
    ipv4: intent.value.mode === "static" && intent.value.ipv4 ? intent.value.ipv4 : null,
    netmask: intent.value.mode === "static" && intent.value.netmask ? intent.value.netmask : null,
    gateway: intent.value.gateway || null,
    dns: intent.value.dns
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean),
    api_host: intent.value.api_host || "127.0.0.1",
    api_port: Number(intent.value.api_port) || 9080,
    hostname: intent.value.hostname || null,
    confirm: false,
  };
}

async function loadNetwork() {
  networkBusy.value = true;
  networkNotice.value = "";
  try {
    const [ifaces, diag, disc, fw, plan] = await Promise.all([
      invoke<Record<string, unknown>>("network_interfaces"),
      invoke<Record<string, unknown>>("network_diagnostics"),
      invoke<Record<string, unknown>>("network_discovery"),
      invoke<Record<string, unknown>>("network_firewall"),
      invoke<Record<string, unknown> | null>("network_plan"),
    ]);
    interfaces.value = (ifaces.data as Array<Record<string, unknown>>) || [];
    diagnostics.value = diag;
    discovery.value = disc;
    firewall.value = fw;
    appliedPlan.value = plan;
    const lanName = (diag.paths as Record<string, any> | undefined)?.cbt_lan?.interface;
    if (!intent.value.interface && interfaces.value.length) {
      const preferred =
        (lanName && interfaces.value.find((i) => i.name === lanName)) ||
        interfaces.value.find((i) => !i.is_loopback) ||
        interfaces.value[0];
      intent.value.interface = String(preferred.name || "");
    }
    if (diagnostics.value?.gateway_guess && !intent.value.gateway) {
      intent.value.gateway = String(diagnostics.value.gateway_guess);
    }
  } catch (e) {
    error.value = String(e);
  } finally {
    networkBusy.value = false;
  }
}

async function validateNetwork() {
  networkBusy.value = true;
  networkNotice.value = "";
  error.value = "";
  try {
    validation.value = await invoke("network_validate", { intent: intentPayload() });
    if (validation.value?.ok) {
      networkNotice.value = "Looks good. Tick confirm, then save the plan.";
      confirmApply.value = true;
    } else {
      confirmApply.value = false;
      error.value = ((validation.value?.errors as string[]) || []).join(" ");
    }
  } catch (e) {
    error.value = String(e);
  } finally {
    networkBusy.value = false;
  }
}

async function applyNetwork() {
  const token = String(validation.value?.confirmation_token || "");
  if (!token) {
    error.value = "Check the settings first (Validate), then save.";
    return;
  }
  if (
    !window.confirm(
      "Save this network plan? If the computer’s IP changes, reconnect using the new address.",
    )
  ) {
    return;
  }
  networkBusy.value = true;
  error.value = "";
  try {
    const payload = { ...intentPayload(), confirm: true };
    appliedPlan.value = await invoke("network_apply", {
      intent: payload,
      confirmationToken: token,
    });
    networkNotice.value =
      "Plan saved. An ICT officer may still need to run the firewall script as administrator.";
    confirmApply.value = false;
    await loadNetwork();
  } catch (e) {
    error.value = String(e);
  } finally {
    networkBusy.value = false;
  }
}

async function loadCredentials(opts?: { force?: boolean }) {
  // Never clobber an in-progress Cloud login form (auto-refresh used to wipe typed values).
  if (!opts?.force && (linkBusy.value || showLinkPanel.value)) {
    return;
  }
  try {
    const creds = await invoke<Record<string, unknown>>("sync_credentials_get");
    linkForm.value.master_base_url = String(creds.master_base_url || "http://127.0.0.1:8001");
    linkForm.value.centre_client_id = String(creds.centre_client_id || "");
    linkForm.value.has_client_secret = creds.has_client_secret === true;
    if (!linkForm.value.has_client_secret) {
      linkForm.value.centre_client_secret = "";
    }
    if (!creds.configured) {
      showLinkForm.value = true;
    }
  } catch {
    /* Runtime may be down; form still usable after refresh */
  }
}

async function saveCredentials() {
  linkBusy.value = true;
  linkNotice.value = "";
  error.value = "";
  try {
    const body: Record<string, unknown> = {
      master_base_url: linkForm.value.master_base_url.trim(),
      centre_client_id: linkForm.value.centre_client_id.trim(),
    };
    const secret = linkForm.value.centre_client_secret.trim();
    if (secret) {
      body.centre_client_secret = secret;
    } else if (!linkForm.value.has_client_secret) {
      error.value = "Paste the client secret from Cloud.";
      return;
    }
    const result = await invoke<Record<string, unknown>>("sync_credentials_put", { body });
    linkForm.value.centre_client_secret = "";
    linkForm.value.has_client_secret = true;
    showLinkForm.value = false;
    error.value = "";
    linkNotice.value = "Linked to Cloud. Centre details are saved on this computer.";
    if (result.cloud_centre && typeof result.cloud_centre === "object") {
      syncStatus.value = {
        ...(syncStatus.value || {}),
        cloud_centre: result.cloud_centre,
        cloud_server: result.cloud_server,
        local_centre_name: result.local_centre_name,
        internet_reachable: true,
        engine: {
          ...((syncStatus.value?.engine as Record<string, unknown>) || {}),
          configured: true,
        },
      };
    }
    await loadSync();
  } catch (e) {
    error.value = String(e);
  } finally {
    linkBusy.value = false;
  }
}

function requestClearCredentials() {
  error.value = "";
  showClearLoginConfirm.value = true;
}

async function confirmClearCredentials() {
  linkBusy.value = true;
  error.value = "";
  try {
    await invoke("sync_credentials_clear");
    showClearLoginConfirm.value = false;
    linkForm.value.centre_client_id = "";
    linkForm.value.centre_client_secret = "";
    linkForm.value.has_client_secret = false;
    showLinkForm.value = true;
    linkNotice.value = "Saved login removed.";
    await loadSync();
    await loadCredentials({ force: true });
    if (active.value === "exams") {
      active.value = "overview";
    }
  } catch (e) {
    error.value = String(e);
  } finally {
    linkBusy.value = false;
  }
}

async function loadSync(opts?: { quiet?: boolean }) {
  const quiet = opts?.quiet === true;
  // Status/package refresh only — never mark syncBusy (that is reserved for Download / Send).
  if (!quiet) syncNotice.value = "";
  try {
    // Status first so Online/Offline always refreshes even if package lists fail.
    syncStatus.value = await invoke<Record<string, unknown>>("sync_status");
    const [pkgs, out, hist] = await Promise.all([
      invoke<Record<string, unknown>>("sync_packages").catch(() => ({ data: [] })),
      invoke<Record<string, unknown>>("sync_outbound").catch(() => ({ data: [] })),
      invoke<Record<string, unknown>>("sync_history").catch(() => ({ data: [] })),
    ]);
    syncPackages.value = (pkgs.data as Array<Record<string, unknown>>) || [];
    syncOutbound.value = (out.data as Array<Record<string, unknown>>) || [];
    syncHistory.value = (hist.data as Array<Record<string, unknown>>) || [];
    await loadCredentials().catch(() => {});
  } catch (e) {
    if (!quiet) error.value = String(e);
  }
}

function requestDownload() {
  // Empty centre: download immediately. Already have papers: confirm override first.
  if (exams.value.length > 0) {
    showDownloadOverrideConfirm.value = true;
    return;
  }
  void runSyncPull();
}

async function confirmDownloadOverride() {
  showDownloadOverrideConfirm.value = false;
  await runSyncPull();
}

function clearDownloadProgressTimer() {
  if (downloadProgressTimer) {
    clearInterval(downloadProgressTimer);
    downloadProgressTimer = null;
  }
}

function beginDownloadProgress() {
  clearDownloadProgressTimer();
  showDownloadProgress.value = true;
  downloadProgress.value = 4;
  downloadProgressLabel.value = "Connecting to Cloud…";
  downloadProgressDetail.value = "Preparing to pull exam packages.";
  downloadProgressDone.value = false;
  downloadProgressFailed.value = false;

  const stages = [
    { at: 18, label: "Connecting to Cloud…", detail: "Checking centre login and reachability." },
    { at: 42, label: "Downloading packages…", detail: "Receiving exam papers from Cloud." },
    { at: 68, label: "Verifying packages…", detail: "Checking signatures and package integrity." },
    { at: 86, label: "Syncing candidates…", detail: "Updating downloaded candidate lists." },
  ];
  let stage = 0;
  downloadProgressTimer = setInterval(() => {
    if (downloadProgressDone.value || downloadProgressFailed.value) return;
    const next = stages[Math.min(stage, stages.length - 1)];
    if (downloadProgress.value < next.at) {
      downloadProgress.value = Math.min(next.at, downloadProgress.value + 3);
    }
    downloadProgressLabel.value = next.label;
    downloadProgressDetail.value = next.detail;
    if (downloadProgress.value >= next.at && stage < stages.length - 1) stage += 1;
    else if (downloadProgress.value >= 86 && downloadProgress.value < 92) {
      downloadProgress.value += 0.4;
      downloadProgressLabel.value = "Almost done…";
      downloadProgressDetail.value = "Finishing download on this centre.";
    }
  }, 320);
}

function finishDownloadProgress(ok: boolean, label: string, detail = "") {
  clearDownloadProgressTimer();
  downloadProgress.value = ok ? 100 : Math.max(downloadProgress.value, 12);
  downloadProgressLabel.value = label;
  downloadProgressDetail.value = detail;
  downloadProgressDone.value = ok;
  downloadProgressFailed.value = !ok;
  showDownloadProgress.value = true;
}

function closeDownloadProgress() {
  if (!downloadProgressDone.value && !downloadProgressFailed.value) return;
  showDownloadProgress.value = false;
  downloadProgress.value = 0;
  downloadProgressLabel.value = "";
  downloadProgressDetail.value = "";
  downloadProgressDone.value = false;
  downloadProgressFailed.value = false;
}

async function runSyncPull() {
  syncBusy.value = true;
  error.value = "";
  beginDownloadProgress();
  try {
    const result = await invoke<Record<string, unknown>>("sync_pull");
    const packages =
      Number(result.packages_verified || 0) + Number(result.packages_ensured || 0);
    const offered = Number(result.packages_offered || 0);
    const removed = Number(result.packages_removed || 0);
    const kept = Number(result.packages_kept || 0);
    const roster = Number(result.roster_candidates || 0);
    if (!result.master_reachable) {
      syncNotice.value =
        "Cannot reach Cloud right now. Check the internet connection and try again.";
      finishDownloadProgress(
        false,
        "Cloud unreachable",
        "Check the internet connection, then try Download again.",
      );
      return;
    }
    const summaryBits: string[] = [];
    if (kept > 0) summaryBits.push(`${kept} on this centre`);
    if (packages > 0) summaryBits.push(`${packages} downloaded`);
    if (removed > 0) summaryBits.push(`${removed} removed`);
    if (offered === 0) summaryBits.push("Cloud offered none");
    syncNotice.value =
      summaryBits.length > 0
        ? `Download reconciled: ${summaryBits.join(", ")}.`
        : "Download finished.";
    const detailBits: string[] = [];
    if (roster > 0) {
      detailBits.push(
        `${roster} candidate${roster === 1 ? "" : "s"} synced to this centre.`,
      );
    }
    if (removed > 0) {
      detailBits.push(
        `Removed ${removed} exam${removed === 1 ? "" : "s"} Cloud no longer offers.`,
      );
    }
    if (offered === 0 && kept === 0) {
      detailBits.push("No exams are available from Cloud for this centre right now.");
    } else if (packages === 0 && removed === 0 && kept > 0) {
      detailBits.push("Local exams already match Cloud.");
    }
    finishDownloadProgress(
      true,
      offered > 0 || kept > 0
        ? `Synced ${kept || offered} exam${(kept || offered) === 1 ? "" : "s"}`
        : removed > 0
          ? "Local exams cleared"
          : "Download finished",
      detailBits.join(" ") || "Local exams now match Cloud.",
    );
    await loadSync({ quiet: true });
    await loadOps({ quiet: true }).catch(() => {});
  } catch (e) {
    error.value = String(e);
    finishDownloadProgress(false, "Download failed", String(e));
  } finally {
    syncBusy.value = false;
  }
}

async function loadExamRosters(examList: Array<Record<string, unknown>>) {
  const next: Record<string, Array<Record<string, unknown>>> = {};
  await Promise.all(
    examList.map(async (exam) => {
      const id = String(exam.package_id || "");
      if (!id) return;
      try {
        const res = await invoke<Record<string, unknown>>("exam_candidates", { examId: id });
        next[id] = (res.data as Array<Record<string, unknown>>) || [];
      } catch {
        next[id] = [];
      }
    }),
  );
  examRosters.value = next;
  const ids = examList.map((e) => String(e.package_id || "")).filter(Boolean);
  if (!ids.length) {
    selectedExamId.value = "";
  } else if (!ids.includes(selectedExamId.value)) {
    selectedExamId.value = ids[0];
  }
}

async function runSyncPush() {
  syncBusy.value = true;
  error.value = "";
  try {
    const result = await invoke<Record<string, unknown>>("sync_push");
    syncNotice.value = result.master_reachable
      ? `Sent ${result.acked} item(s) to Cloud.`
      : "Cannot reach Cloud. Your local results are kept and can be sent later.";
    await loadSync({ quiet: true });
  } catch (e) {
    error.value = String(e);
  } finally {
    syncBusy.value = false;
  }
}

async function retryOutbound(eventId: string) {
  syncBusy.value = true;
  try {
    await invoke("sync_retry", { eventId });
    syncNotice.value = "Queued again for sending.";
    await loadSync({ quiet: true });
  } catch (e) {
    error.value = String(e);
  } finally {
    syncBusy.value = false;
  }
}

async function loadOps(opts?: { quiet?: boolean }) {
  const quiet = opts?.quiet === true;
  if (!quiet) opsBusy.value = true;
  try {
    const [ov, ex, ws, hw] = await Promise.all([
      invoke<Record<string, unknown>>("ops_overview"),
      invoke<Record<string, unknown>>("exams_list"),
      invoke<Record<string, unknown>>("workstations_list"),
      invoke<Record<string, unknown>>("hardware_list"),
    ]);
    opsOverview.value = ov;
    exams.value = (ex.data as Array<Record<string, unknown>>) || [];
    workstations.value = (ws.data as Array<Record<string, unknown>>) || [];
    hardware.value = (hw.data as Array<Record<string, unknown>>) || [];
    await loadExamRosters(exams.value);
    if (active.value === "hardware") {
      await loadCentreSettings({ quiet: true }).catch(() => {});
    }
  } catch (e) {
    if (!quiet) error.value = String(e);
  } finally {
    if (!quiet) opsBusy.value = false;
  }
}

async function loadCentreSettings(opts?: { quiet?: boolean }) {
  const quiet = opts?.quiet === true;
  if (!quiet) settingsBusy.value = true;
  try {
    const payload = await invoke<Record<string, unknown>>("centre_settings_get");
    const data = (payload.data as Record<string, unknown>) || payload;
    attendanceCameraEnabled.value = data.attendance_camera_enabled !== false;
  } catch (e) {
    if (!quiet) error.value = String(e);
  } finally {
    if (!quiet) settingsBusy.value = false;
  }
}

async function saveCentreSettings() {
  settingsBusy.value = true;
  settingsNotice.value = "";
  error.value = "";
  try {
    const payload = await invoke<Record<string, unknown>>("centre_settings_put", {
      body: {
        attendance_camera_enabled: attendanceCameraEnabled.value,
      },
    });
    const data = (payload.data as Record<string, unknown>) || payload;
    attendanceCameraEnabled.value = data.attendance_camera_enabled !== false;
    settingsNotice.value = attendanceCameraEnabled.value
      ? "Candidate webcam monitoring is on."
      : "Candidate webcam monitoring is off.";
  } catch (e) {
    error.value = String(e);
  } finally {
    settingsBusy.value = false;
  }
}

function connectOpsWs() {
  try {
    opsWs?.close();
    const base = endpoints.value?.base_url || "http://127.0.0.1:9080";
    const wsUrl = base.replace(/^http/, "ws") + "/v1/ws/ops";
    opsWs = new WebSocket(wsUrl);
    opsWs.onmessage = () => {
      if (["exams", "workstations", "hardware", "overview"].includes(active.value)) {
        loadOps({ quiet: true }).catch(() => {});
      }
    };
  } catch {
    /* polling via refresh covers offline WS */
  }
}

async function assignPc(workstationId: string, examId: string | null) {
  opsBusy.value = true;
  try {
    await invoke("workstation_assign", { workstationId, examId });
    opsNotice.value = "Candidate PC assignment saved.";
    await loadOps();
  } catch (e) {
    error.value = String(e);
  } finally {
    opsBusy.value = false;
  }
}


async function registerHardware() {
  opsBusy.value = true;
  try {
    await invoke("hardware_register", {
      body: {
        kind: hwForm.value.kind,
        manufacturer: hwForm.value.manufacturer || null,
        model: hwForm.value.model || null,
        driver_version: hwForm.value.driver_version || null,
      },
    });
    opsNotice.value = "Device registered.";
    hwForm.value.manufacturer = "";
    hwForm.value.model = "";
    hwForm.value.driver_version = "";
    await loadOps();
  } catch (e) {
    error.value = String(e);
  } finally {
    opsBusy.value = false;
  }
}

async function diagnoseHardware(id: string) {
  opsBusy.value = true;
  try {
    await invoke("hardware_diagnose", { deviceId: id, status: "ok" });
    opsNotice.value = "Device marked OK.";
    await loadOps();
  } catch (e) {
    error.value = String(e);
  } finally {
    opsBusy.value = false;
  }
}

async function waitForRuntime(timeoutMs = 20000) {
  const started = Date.now();
  while (Date.now() - started < timeoutMs) {
    try {
      const h = await invoke<string>("runtime_health");
      if (h.trim() === "ok") return true;
    } catch {
      /* still coming up */
    }
    await new Promise((r) => setTimeout(r, 700));
  }
  return false;
}

function clearRuntimeProgressTimer() {
  if (runtimeProgressTimer) {
    clearInterval(runtimeProgressTimer);
    runtimeProgressTimer = null;
  }
}

function beginRuntimeProgress(mode: "start" | "restart") {
  clearRuntimeProgressTimer();
  runtimeProgressMode.value = mode;
  showRuntimeProgress.value = true;
  runtimeProgress.value = 6;
  runtimeProgressDone.value = false;
  runtimeProgressFailed.value = false;
  if (mode === "start") {
    runtimeProgressLabel.value = "Launching exam service…";
    runtimeProgressDetail.value = "Starting centre-runtime on this computer.";
  } else {
    runtimeProgressLabel.value = "Stopping exam service…";
    runtimeProgressDetail.value = "Candidate PCs may briefly disconnect.";
  }
  const stages =
    mode === "start"
      ? [
          { at: 28, label: "Launching exam service…", detail: "Starting centre-runtime on this computer." },
          { at: 58, label: "Waiting for health check…", detail: "Confirming the service answers on this machine." },
          { at: 84, label: "Almost ready…", detail: "Refreshing local network status." },
        ]
      : [
          { at: 24, label: "Stopping exam service…", detail: "Releasing the previous process." },
          { at: 52, label: "Starting again…", detail: "Launching centre-runtime." },
          { at: 82, label: "Waiting for health check…", detail: "Confirming the service is back online." },
        ];
  let stage = 0;
  runtimeProgressTimer = setInterval(() => {
    if (runtimeProgressDone.value || runtimeProgressFailed.value) return;
    const next = stages[Math.min(stage, stages.length - 1)];
    if (runtimeProgress.value < next.at) {
      runtimeProgress.value = Math.min(next.at, runtimeProgress.value + 2.5);
    }
    runtimeProgressLabel.value = next.label;
    runtimeProgressDetail.value = next.detail;
    if (runtimeProgress.value >= next.at && stage < stages.length - 1) stage += 1;
    else if (runtimeProgress.value >= 84 && runtimeProgress.value < 92) {
      runtimeProgress.value += 0.35;
    }
  }, 280);
}

function finishRuntimeProgress(ok: boolean, label: string, detail = "") {
  clearRuntimeProgressTimer();
  runtimeProgress.value = ok ? 100 : Math.max(runtimeProgress.value, 14);
  runtimeProgressLabel.value = label;
  runtimeProgressDetail.value = detail;
  runtimeProgressDone.value = ok;
  runtimeProgressFailed.value = !ok;
  showRuntimeProgress.value = true;
}

function closeRuntimeProgress() {
  if (!runtimeProgressDone.value && !runtimeProgressFailed.value) return;
  showRuntimeProgress.value = false;
  runtimeProgress.value = 0;
  runtimeProgressLabel.value = "";
  runtimeProgressDetail.value = "";
  runtimeProgressDone.value = false;
  runtimeProgressFailed.value = false;
}

const runtimeProgressWorkingTitle = computed(() =>
  runtimeProgressMode.value === "restart" ? "Restarting exam service" : "Starting exam service",
);
const runtimeProgressDoneTitle = computed(() =>
  runtimeProgressMode.value === "restart" ? "Exam service restarted" : "Exam service started",
);
const runtimeProgressFailedTitle = computed(() =>
  runtimeProgressMode.value === "restart" ? "Restart failed" : "Start failed",
);

async function startRuntime() {
  restartBusy.value = true;
  restartNotice.value = "";
  error.value = "";
  beginRuntimeProgress("start");
  try {
    const result = await invoke<Record<string, unknown>>("runtime_start");
    if (result.already_running) {
      finishRuntimeProgress(true, "Exam service is already running", "No restart was needed.");
      restartNotice.value = "Exam service is already running.";
      await refresh();
      return;
    }
    runtimeProgressLabel.value = "Waiting for health check…";
    runtimeProgressDetail.value = "Confirming the service answers on this machine.";
    const up = await waitForRuntime(30000);
    if (up) {
      finishRuntimeProgress(true, "Exam service is running", "Candidate PCs can join from the centre network.");
      restartNotice.value = "Exam service is running.";
      await refresh();
    } else {
      finishRuntimeProgress(
        false,
        "Service did not come up in time",
        "Check the database, or set CENTRE_RUNTIME_BIN and try again.",
      );
      error.value =
        "Start was requested, but the exam service did not come up in time. Check the database, or set CENTRE_RUNTIME_BIN and try again.";
    }
  } catch (e) {
    finishRuntimeProgress(false, "Could not start exam service", String(e));
    error.value = String(e);
  } finally {
    restartBusy.value = false;
    if (restartNotice.value) {
      setTimeout(() => {
        restartNotice.value = "";
      }, 5000);
    }
  }
}

function requestRestartRuntime() {
  if (!runtimeOk.value) {
    void startRuntime();
    return;
  }
  showRestartConfirm.value = true;
}

async function confirmRestartRuntime() {
  showRestartConfirm.value = false;
  await restartRuntime();
}

async function restartRuntime() {
  restartBusy.value = true;
  restartNotice.value = "";
  error.value = "";
  beginRuntimeProgress("restart");
  try {
    await invoke<Record<string, unknown>>("runtime_restart");
    runtimeProgressLabel.value = "Starting again…";
    runtimeProgressDetail.value = "Waiting for the service to answer.";
    // Give the old process a moment to release the port.
    await new Promise((r) => setTimeout(r, 1200));
    const up = await waitForRuntime(25000);
    if (up) {
      finishRuntimeProgress(true, "Exam service is back online", "Candidate computers can reconnect shortly.");
      restartNotice.value = "Exam service is back online.";
      await refresh();
    } else {
      finishRuntimeProgress(
        false,
        "Service did not come back in time",
        "Use Start on Server & network if the service stays down.",
      );
      error.value =
        "Restart was requested, but the service did not come back in time. Use Start on Server & network if needed.";
    }
  } catch (e) {
    finishRuntimeProgress(false, "Could not restart exam service", String(e));
    error.value = String(e);
  } finally {
    restartBusy.value = false;
    if (restartNotice.value) {
      setTimeout(() => {
        restartNotice.value = "";
      }, 5000);
    }
  }
}

async function refresh(opts?: { silent?: boolean }) {
  const silent = opts?.silent === true;
  const linking = showLinkPanel.value || linkBusy.value;
  if (!silent) {
    refreshing.value = true;
    error.value = "";
  }
  try {
    const [h, s, r, a] = await Promise.allSettled([
      invoke<string>("runtime_health"),
      invoke<Record<string, unknown>>("runtime_status"),
      invoke<Record<string, unknown>>("runtime_ready"),
      invoke<Record<string, unknown>>("runtime_admin"),
    ]);
    health.value = h.status === "fulfilled" ? h.value.trim() : "down";
    status.value = s.status === "fulfilled" ? s.value : null;
    ready.value = r.status === "fulfilled" ? r.value : null;
    admin.value = a.status === "fulfilled" ? a.value : null;
    if (!silent && !linking) {
      if (h.status === "rejected") {
        error.value = String(h.reason);
      } else if (a.status === "rejected") {
        error.value = String(a.reason);
      }
    }
    if (active.value === "runtime" || active.value === "overview") {
      await loadNetwork().catch(() => {});
    }
    if (active.value === "exams" || active.value === "overview") {
      await loadSync({ quiet: silent }).catch(() => {});
    }
    if (
      !linking &&
      ["overview", "exams", "workstations", "hardware"].includes(active.value)
    ) {
      await loadOps({ quiet: silent }).catch(() => {});
    }
  } finally {
    if (!silent) {
      refreshing.value = false;
    }
  }
}

async function selectNav(id: NavId) {
  if (id === "exams" && !centreLinked.value) {
    openCentreLink();
    active.value = "overview";
    error.value = "Link this centre to Cloud before opening Examinations.";
    await loadCredentials({ force: true }).catch(() => {});
    return;
  }
  active.value = id;
  if (id === "runtime") await loadNetwork();
  if (id === "exams") {
    await loadSync();
    await loadOps();
  }
  if (["workstations", "hardware", "overview"].includes(id)) await loadOps();
  if (id === "overview") {
    await loadNetwork().catch(() => {});
    await loadSync().catch(() => {});
  }
}

function onDocumentClick() {
  if (candidateActionMenuKey.value) candidateActionMenuKey.value = "";
}

onMounted(async () => {
  try {
    appInfo.value = await invoke("app_info");
    endpoints.value = await invoke("runtime_endpoints");
  } catch (e) {
    error.value = String(e);
  }
  await loadCredentials({ force: true }).catch(() => {});
  await refresh();
  connectOpsWs();
  document.addEventListener("click", onDocumentClick);
  // Background poll: no spinner, and do not disturb Cloud login.
  timer = setInterval(() => {
    refresh({ silent: true }).catch(() => {});
  }, 8000);
});

onUnmounted(() => {
  if (timer) clearInterval(timer);
  clearDownloadProgressTimer();
  clearRuntimeProgressTimer();
  document.removeEventListener("click", onDocumentClick);
  opsWs?.close();
});
</script>

<template>
  <div class="shell" :class="{ 'has-rail': showCentreRail }">
    <aside class="side">
      <div class="brand">
        <span class="mark">CBT</span>
        <div>
          <strong>Centre Manager</strong>
          <p>Exam centre control</p>
        </div>
      </div>

      <div class="runtime-chip centre-status-chip">
        <span class="pulse" :class="runtimeOk ? 'on' : 'off'" aria-hidden="true" />
        <div class="centre-status-copy">
          <strong>{{ cloudCentreLabel || "This centre" }}</strong>
          <span class="label">
            Exam server {{ runtimeOk ? "running" : "not running" }}
          </span>
        </div>
      </div>

      <nav aria-label="Main menu">
        <button
          v-for="item in nav"
          :key="item.id"
          type="button"
          :class="{
            active: active === item.id,
            locked: item.id === 'exams' && !centreLinked,
          }"
          :title="
            item.id === 'exams' && !centreLinked
              ? 'Link this centre before opening Examinations'
              : undefined
          "
          @click="selectNav(item.id)"
        >
          <component :is="item.icon" :size="15" aria-hidden="true" />
          <span class="nav-label">{{ item.label }}</span>
          <span v-if="item.soon" class="soon">Soon</span>
          <span v-else-if="item.id === 'exams' && !centreLinked" class="soon">Link</span>
        </button>
      </nav>

      <p class="side-note">
        <Info :size="14" aria-hidden="true" />
        <span>You can close this window anytime. The exam service keeps running in the background.</span>
      </p>
    </aside>

    <main class="main">
      <header class="top" :class="{ 'top-home': active === 'overview' }">
        <div
          v-if="
            active !== 'overview' &&
            active !== 'runtime' &&
            active !== 'exams' &&
            active !== 'workstations'
          "
        >
          <h1>{{ activeNav.label }}</h1>
          <p class="sub">{{ activeNav.blurb }}</p>
        </div>
        <div v-else class="top-spacer" />
      </header>

      <p v-if="error" class="banner" role="alert">
        <ShieldAlert :size="16" aria-hidden="true" />
        <span>{{ error }}</span>
      </p>

      <!-- HOME -->
      <section v-if="active === 'overview'" class="stack home-page">
        <header class="page-intro">
          <p class="greeting">{{ greeting }}</p>
          <h1>{{ homeHeadline }}</h1>
          <p class="lede">{{ homeSupport }}</p>
        </header>

        <div class="status-strip" :class="centreReady && centreLinked ? 'is-ok' : 'is-warn'">
          <div class="status-strip-main">
            <CheckCircle2 v-if="centreReady && centreLinked" :size="20" aria-hidden="true" />
            <ShieldAlert v-else :size="20" aria-hidden="true" />
            <div>
              <strong>{{ homeHeadline }}</strong>
              <span>{{ uptimeLabel !== "—" && runtimeOk ? `Uptime ${uptimeLabel}` : "Status updates automatically" }}</span>
            </div>
          </div>
          <div class="status-strip-actions">
            <button
              v-if="!centreLinked"
              type="button"
              class="btn btn-primary"
              @click="openCentreLink"
            >
              <KeyRound :size="15" aria-hidden="true" />
              Configure login
            </button>
            <button
              v-else
              type="button"
              class="btn btn-primary"
              @click="openExamsOrLink"
            >
              <CloudDownload :size="15" aria-hidden="true" />
              Get exams
            </button>
            <button type="button" class="btn" @click="selectNav('runtime')">
              <Wifi :size="15" aria-hidden="true" />
              Network
            </button>
          </div>
        </div>

        <div class="metric-row">
          <div class="metric">
            <span>Join address</span>
            <strong class="mono">{{ studentIp }}</strong>
            <button
              type="button"
              class="icon-btn"
              title="Copy join address"
              :disabled="!joinAddressSet"
              @click="copyJoinAddress"
            >
              <Copy :size="14" aria-hidden="true" />
            </button>
            <em v-if="copyNotice">{{ copyNotice }}</em>
          </div>
          <div class="metric">
            <span>Examinations</span>
            <strong>{{ exams.length || packageCount }}</strong>
          </div>
          <div class="metric">
            <span>PCs online</span>
            <strong>{{ onlinePcs }}</strong>
          </div>
          <div class="metric">
            <span>Ready now</span>
            <strong>{{ readyExamCount }}</strong>
          </div>
        </div>

        <section class="block">
          <h2>Readiness</h2>
          <ul class="check-list">
            <li v-for="item in readinessChecks" :key="item.id" :class="{ ok: item.ok }">
              <span class="check-mark" aria-hidden="true">
                <Check v-if="item.ok" :size="12" />
              </span>
              {{ item.label }}
            </li>
          </ul>
        </section>
      </section>

      <!-- SERVER & NETWORK -->
      <section v-else-if="active === 'runtime'" class="stack network-page">
        <header class="page-intro">
          <h1>{{ networkHeadline }}</h1>
          <p class="lede">{{ networkSupport }}</p>
        </header>

        <div class="status-strip" :class="runtimeOk ? 'is-ok' : 'is-warn'">
          <div class="status-strip-main">
            <CheckCircle2 v-if="runtimeOk" :size="20" aria-hidden="true" />
            <ShieldAlert v-else :size="20" aria-hidden="true" />
            <div>
              <strong>{{ networkHeadline }}</strong>
              <span>
                {{
                  runtimeOk
                    ? "Closing Manager will not stop the exam service."
                    : "Start the exam service before candidates arrive."
                }}
              </span>
              <em v-if="restartNotice">{{ restartNotice }}</em>
            </div>
          </div>
          <div class="status-strip-actions">
            <button
              v-if="!runtimeOk"
              type="button"
              class="btn btn-primary"
              :disabled="restartBusy"
              @click="startRuntime"
            >
              <RotateCcw :size="15" :class="{ spin: restartBusy }" aria-hidden="true" />
              {{ restartBusy ? "Starting…" : "Start" }}
            </button>
            <button
              v-else
              type="button"
              class="btn"
              :disabled="restartBusy"
              @click="requestRestartRuntime"
            >
              <RotateCcw :size="15" :class="{ spin: restartBusy }" aria-hidden="true" />
              {{ restartBusy ? "Restarting…" : "Restart" }}
            </button>
          </div>
        </div>

        <section class="block join-block">
          <div class="block-head">
            <h2>How candidates join</h2>
            <span class="pill" :class="discovery ? 'pill-ok' : 'pill-bad'">
              {{ discovery ? "Ready" : "Not ready" }}
            </span>
          </div>
          <template v-if="discovery">
            <dl class="detail-list join-facts">
              <div>
                <dt>Centre name</dt>
                <dd>{{ joinHallName }}</dd>
              </div>
              <div class="join-copy-row">
                <dt>Browser URL</dt>
                <dd class="mono select-all">{{ joinManualUrl || "—" }}</dd>
                <button
                  type="button"
                  class="icon-btn"
                  title="Copy browser URL"
                  :disabled="!joinManualUrl"
                  @click="copyJoinUrl"
                >
                  <Copy :size="14" aria-hidden="true" />
                </button>
              </div>
              <div class="join-copy-row">
                <dt>Safety code</dt>
                <dd class="mono select-all">{{ joinSafetyCode || "—" }}</dd>
                <button
                  type="button"
                  class="icon-btn"
                  title="Copy safety code"
                  :disabled="!joinSafetyCode"
                  @click="copySafetyCode"
                >
                  <Copy :size="14" aria-hidden="true" />
                </button>
              </div>
            </dl>
            <p v-if="copyNotice" class="inline-ok">{{ copyNotice }}</p>
            <p class="block-note">Compare this safety code with candidate screens before the exam.</p>
          </template>
          <p v-else class="block-note">
            {{
              runtimeOk
                ? "Waiting for join details from the exam service…"
                : "Press Start above to launch the exam service and get the join URL."
            }}
          </p>
        </section>

        <div class="metric-row network-paths">
          <div class="metric">
            <span>Cloud path</span>
            <strong class="mono">{{ internetIp }}</strong>
            <em class="path-hint">{{ paths?.internet?.interface || "checking…" }}</em>
          </div>
          <div class="metric">
            <span>Centre path</span>
            <strong class="mono">{{ studentIp }}</strong>
            <em class="path-hint">{{ paths?.cbt_lan?.interface || "checking…" }}</em>
          </div>
        </div>

        <section class="block ict-drawer">
          <button type="button" class="raw-toggle" @click="showIctTools = !showIctTools">
            {{ showIctTools ? "Hide ICT tools" : "For ICT: network & firewall" }}
          </button>
          <div v-if="showIctTools" class="advanced-block ict-tools">
            <div class="ict-section">
              <div class="ict-section-head">
                <div>
                  <h3>Network cards</h3>
                  <p class="ict-section-note">Adapters this computer can use for Cloud or candidate PCs.</p>
                </div>
                <button type="button" class="btn" :disabled="networkBusy" @click="loadNetwork">
                  {{ networkBusy ? "Scanning…" : "Scan again" }}
                </button>
              </div>
              <div v-if="interfaces.length" class="iface-list">
                <div
                  v-for="iface in interfaces.filter((i) => !i.is_loopback)"
                  :key="String(iface.name)"
                  class="iface"
                >
                  <div class="iface-top">
                    <strong class="iface-name" :title="String(iface.name)">{{ iface.name }}</strong>
                    <span class="pill pill-muted">{{ iface.kind }}</span>
                  </div>
                  <p class="iface-ips mono">
                    {{
                      ((iface.ipv4 as Array<Record<string, unknown>>) || [])
                        .map((a) => a.ip)
                        .join(", ") || "No address yet"
                    }}
                  </p>
                </div>
              </div>
              <p v-else class="copy">No network cards found. Is the exam service running?</p>
            </div>

            <div class="ict-section">
              <div class="ict-section-head">
                <div>
                  <h3>IP settings</h3>
                  <p class="ict-section-note">Only change these if an ICT officer asks you to.</p>
                </div>
              </div>
              <div class="form-grid ict-form-grid">
                <label>
                  Network card
                  <select v-model="intent.interface">
                    <option disabled value="">Select…</option>
                    <option
                      v-for="iface in interfaces"
                      :key="String(iface.name)"
                      :value="String(iface.name)"
                    >
                      {{ iface.name }}
                    </option>
                  </select>
                </label>
                <label>
                  How to get an address
                  <select v-model="intent.mode">
                    <option value="dhcp">Automatic (DHCP)</option>
                    <option value="static">Fixed address</option>
                  </select>
                </label>
                <label v-if="intent.mode === 'static'">
                  Fixed IP
                  <input v-model="intent.ipv4" placeholder="192.168.10.10" />
                </label>
                <label v-if="intent.mode === 'static'">
                  Subnet mask
                  <input v-model="intent.netmask" placeholder="255.255.255.0" />
                </label>
                <label>
                  Gateway
                  <input v-model="intent.gateway" placeholder="192.168.10.1" />
                </label>
                <label>
                  DNS servers
                  <input v-model="intent.dns" placeholder="1.1.1.1, 8.8.8.8" />
                </label>
                <label>
                  Listen address
                  <input v-model="intent.api_host" placeholder="0.0.0.0" />
                </label>
                <label>
                  Port
                  <input v-model.number="intent.api_port" type="number" min="1" max="65535" />
                </label>
              </div>
              <div class="actions ict-actions">
                <button type="button" class="btn" :disabled="networkBusy" @click="validateNetwork">
                  Check settings
                </button>
                <button
                  type="button"
                  class="btn btn-primary"
                  :disabled="networkBusy || !confirmApply"
                  @click="applyNetwork"
                >
                  Save plan
                </button>
              </div>
              <p v-if="networkNotice" class="copy ok">{{ networkNotice }}</p>
              <ul v-if="(validation?.warnings as string[] | undefined)?.length" class="notes">
                <li v-for="(w, idx) in (validation?.warnings as string[])" :key="idx">{{ w }}</li>
              </ul>
            </div>

            <div class="ict-section">
              <div class="ict-section-head">
                <div>
                  <h3>Firewall scripts</h3>
                  <p class="ict-section-note">
                    {{ firewall?.summary || "Scan network cards above first." }}
                  </p>
                </div>
              </div>
              <div
                v-if="((firewall?.scripts as Array<Record<string, unknown>>) || []).length"
                class="firewall-scripts"
              >
                <article
                  v-for="(script, idx) in ((firewall?.scripts as Array<Record<string, unknown>>) || [])"
                  :key="idx"
                  class="firewall-script"
                >
                  <header class="firewall-script-head">
                    <strong>{{ script.title || `Script ${idx + 1}` }}</strong>
                  </header>
                  <pre class="raw">{{ script.body }}</pre>
                </article>
              </div>
              <p v-else class="copy">No firewall scripts yet. Scan network cards first.</p>
            </div>

            <div class="ict-section">
              <button type="button" class="raw-toggle" @click="showAdvanced = !showAdvanced">
                {{ showAdvanced ? "Hide service details" : "Service details" }}
              </button>
              <dl v-if="showAdvanced" class="detail-list tight">
                <div>
                  <dt>Run mode</dt>
                  <dd>{{ processMode }}</dd>
                </div>
                <div>
                  <dt>Listen address</dt>
                  <dd class="mono">{{ admin?.bind ?? status?.bind ?? "—" }}</dd>
                </div>
                <div>
                  <dt>Admin password set</dt>
                  <dd>{{ endpoints?.admin_token_configured ? "Yes" : "No" }}</dd>
                </div>
              </dl>
            </div>
          </div>
        </section>
      </section>

      <!-- EXAMS — one Download, then candidates already on this computer -->
      <section v-else-if="active === 'exams'" class="stack exams-page">
        <header class="page-intro exams-intro">
          <div class="exams-intro-row">
            <div class="exams-intro-copy">
              <h1>{{ examsHeadline }}</h1>
              <p class="lede">{{ examsSupport }}</p>
            </div>
            <div class="exams-download-actions">
              <button
                type="button"
                class="btn btn-primary btn-download"
                :disabled="syncBusy || !masterOnline"
                @click="requestDownload"
              >
                <CloudDownload :size="16" aria-hidden="true" />
                {{ syncBusy ? "Downloading…" : "Download exams" }}
              </button>
              <button
                type="button"
                class="btn"
                :disabled="syncBusy || (!toSendTotal && !deadOut)"
                @click="runSyncPush"
              >
                <CloudUpload :size="15" aria-hidden="true" />
                Send results
                <span v-if="pendingResultsOut || deadOut" class="btn-count">
                  {{ pendingResultsOut || deadOut }}
                </span>
              </button>
            </div>
          </div>
        </header>
        <p v-if="syncNotice" class="inline-ok">{{ syncNotice }}</p>
        <p v-if="cloudIdentityUnconfirmed" class="inline-warn">
          Could not confirm which centre this is — check the Cloud login in the right panel.
        </p>
        <section class="block">
          <div class="exams-tabs" role="tablist" aria-label="Candidate lists">
            <button
              type="button"
              role="tab"
              class="exams-tab"
              :class="{ active: examsTab === 'downloaded' }"
              :aria-selected="examsTab === 'downloaded'"
              @click="examsTab = 'downloaded'"
            >
              Downloaded
              <span class="exams-tab-count">({{ selectedExamCandidateTotal }})</span>
            </button>
            <button
              type="button"
              role="tab"
              class="exams-tab"
              :class="{ active: examsTab === 'tosend' }"
              :aria-selected="examsTab === 'tosend'"
              @click="examsTab = 'tosend'"
            >
              To send
              <span class="exams-tab-count">({{ toSendTotal }})</span>
            </button>
          </div>

          <template v-if="examsTab === 'downloaded'">
            <div class="block-head exams-roster-head">
              <h2>
                Downloaded candidates
                <template v-if="exams.length">({{ selectedExamCandidateTotal }})</template>
              </h2>
              <label v-if="exams.length" class="exams-select-label">
                <span class="sr-only">Exam</span>
                <select v-model="selectedExamId" class="control exams-select">
                  <option
                    v-for="exam in exams"
                    :key="String(exam.package_id)"
                    :value="String(exam.package_id)"
                  >
                    {{ exam.title || "Examination" }}
                  </option>
                </select>
              </label>
            </div>
            <p v-if="opsNotice" class="inline-ok">{{ opsNotice }}</p>
            <article
              v-if="selectedExam"
              class="exam-row"
              :class="{
                'is-ready':
                  selectedExam.readiness === 'ready' || selectedExam.readiness === 'in_progress',
                'is-closed': selectedExam.readiness === 'closed',
              }"
            >
              <div class="exam-row-main">
                <div>
                  <h3>{{ selectedExam.title || "Examination" }}</h3>
                  <p>
                    <template v-if="selectedExam.version">Version {{ selectedExam.version }} · </template>
                    Ready for candidates
                  </p>
                </div>
                <label class="exam-search">
                  <Search :size="14" aria-hidden="true" />
                  <span class="sr-only">Search candidates</span>
                  <input
                    v-model="rosterSearch"
                    type="search"
                    class="control"
                    placeholder="Search name, number, programme, level…"
                  />
                </label>
              </div>

              <div v-if="selectedExamCandidates.length" class="exam-candidate-list">
                <table class="exam-candidate-table exam-candidate-table-actions">
                  <thead>
                    <tr>
                      <th>Candidate</th>
                      <th>Programme</th>
                      <th>Level</th>
                      <th>Attempt</th>
                      <th class="exam-actions-col">Actions</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr
                      v-for="person in pagedExamCandidates"
                      :key="String(person.candidate_id || person.candidate_number)"
                    >
                      <td>
                        <div class="exam-candidate-id">
                          <span class="exam-candidate-number mono">{{ person.candidate_number }}</span>
                          <span class="exam-candidate-name">{{ person.candidate_name || "Candidate" }}</span>
                        </div>
                      </td>
                      <td>{{ academicCode(person.programme) || "—" }}</td>
                      <td>{{ academicCode(person.level) || "—" }}</td>
                      <td>
                        <span
                          class="pill"
                          :class="
                            isLiveAttempt(person) || attemptStatusOf(person) === 'submitted'
                              ? 'pill-ok'
                              : attemptStatusOf(person) === 'ended'
                                ? 'pill-bad'
                                : 'pill-warn'
                          "
                        >
                          {{ attemptStatusLabel(person) }}
                        </span>
                      </td>
                      <td class="exam-actions-cell">
                        <div class="exam-actions">
                          <button
                            type="button"
                            class="btn btn-sm exam-actions-trigger"
                            :aria-expanded="candidateActionMenuKey === candidateRowKey(person)"
                            @click.stop="toggleCandidateActions(person)"
                          >
                            Actions
                            <EllipsisVertical :size="14" aria-hidden="true" />
                          </button>
                          <div
                            v-if="candidateActionMenuKey === candidateRowKey(person)"
                            class="exam-actions-menu"
                            role="menu"
                          >
                            <button
                              type="button"
                              role="menuitem"
                              :disabled="!canBeginAttempt(person) || candidateActionBusy"
                              @click="requestCandidateAction(person, 'start')"
                            >
                              Begin attempt
                            </button>
                            <button
                              type="button"
                              role="menuitem"
                              :disabled="!canEndAttempt(person) || candidateActionBusy"
                              @click="requestCandidateAction(person, 'end')"
                            >
                              End exam
                            </button>
                            <button
                              type="button"
                              role="menuitem"
                              :disabled="!canRestartAttempt(person) || candidateActionBusy"
                              @click="requestCandidateAction(person, 'restart')"
                            >
                              Restart exam
                            </button>
                            <button
                              type="button"
                              role="menuitem"
                              :disabled="!canAdjustTime(person) || candidateActionBusy"
                              @click="requestCandidateAction(person, 'adjust_time')"
                            >
                              Adjust time
                            </button>
                            <button
                              type="button"
                              role="menuitem"
                              :disabled="!canUnlockSeat(person) || candidateActionBusy"
                              @click="requestCandidateAction(person, 'unlock')"
                            >
                              Unlock seat
                            </button>
                          </div>
                        </div>
                      </td>
                    </tr>
                  </tbody>
                </table>
              </div>
              <p v-else class="exam-candidate-empty">
                <template v-if="selectedExamCandidatesAll.length && rosterSearch.trim()">
                  No candidates match “{{ rosterSearch.trim() }}”.
                </template>
                <template v-else>
                  No candidates in this download yet. Re-download when Cloud has the roster.
                </template>
              </p>

              <div class="exam-roster-footer">
                <div v-if="selectedExamCandidates.length" class="exam-roster-pager">
                  <span>{{ rosterPageLabel }}</span>
                  <button
                    type="button"
                    class="btn btn-sm"
                    :disabled="rosterPage <= 1"
                    aria-label="Previous page"
                    @click="rosterPage = Math.max(1, rosterPage - 1)"
                  >
                    <ChevronLeft :size="14" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="btn btn-sm"
                    :disabled="rosterPage >= rosterPageCount"
                    aria-label="Next page"
                    @click="rosterPage = Math.min(rosterPageCount, rosterPage + 1)"
                  >
                    <ChevronRight :size="14" aria-hidden="true" />
                  </button>
                </div>
              </div>
            </article>
            <article v-else class="exam-row roster-empty">
              <div class="roster-empty-icon" aria-hidden="true">
                <CloudDownload :size="22" />
              </div>
              <div class="roster-empty-copy">
                <strong>Nothing downloaded yet</strong>
                <p>Press Download exams when Cloud is online. Papers and candidate lists will show up here.</p>
              </div>
            </article>
          </template>

          <template v-else>
            <div class="block-head exams-roster-head">
              <h2>To send to Cloud ({{ toSendTotal }})</h2>
              <label class="exam-search">
                <Search :size="14" aria-hidden="true" />
                <span class="sr-only">Search candidates to send</span>
                <input
                  v-model="toSendSearch"
                  type="search"
                  class="control"
                  placeholder="Search name, number, exam, programme…"
                />
              </label>
            </div>
            <article class="exam-row exam-row-tosend">
              <div v-if="toSendCandidates.length" class="exam-candidate-list">
                <table class="exam-candidate-table exam-candidate-table-tosend">
                  <thead>
                    <tr>
                      <th>Candidate</th>
                      <th>Exam</th>
                      <th>Programme</th>
                      <th>Level</th>
                      <th>Status</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr
                      v-for="person in pagedToSendCandidates"
                      :key="`${person.exam_id}:${person.candidate_number}`"
                    >
                      <td>
                        <div class="exam-candidate-id">
                          <span class="exam-candidate-number mono">{{ person.candidate_number }}</span>
                          <span class="exam-candidate-name">{{ person.candidate_name || "Candidate" }}</span>
                        </div>
                      </td>
                      <td>{{ person.exam_title }}</td>
                      <td>{{ academicCode(person.programme) || "—" }}</td>
                      <td>{{ academicCode(person.level) || "—" }}</td>
                      <td>
                        <span
                          class="pill"
                          :class="person.status === 'dead' ? 'pill-bad' : 'pill-warn'"
                          :title="person.last_error ? String(person.last_error) : undefined"
                        >
                          {{ person.status_label }}
                        </span>
                      </td>
                    </tr>
                  </tbody>
                </table>
              </div>
              <div v-else-if="toSendTotal && toSendSearch.trim()" class="exam-candidate-empty">
                No candidates match “{{ toSendSearch.trim() }}”.
              </div>
              <div v-else class="roster-empty roster-empty-inline">
                <div class="roster-empty-icon" aria-hidden="true">
                  <CloudUpload :size="20" />
                </div>
                <div class="roster-empty-copy">
                  <strong>Nothing waiting to send</strong>
                  <p>After candidates sit, their records appear here until Cloud receives them.</p>
                </div>
              </div>

              <div class="exam-roster-footer">
                <div v-if="toSendCandidates.length" class="exam-roster-pager">
                  <span>{{ toSendPageLabel }}</span>
                  <button
                    type="button"
                    class="btn btn-sm"
                    :disabled="toSendPage <= 1"
                    aria-label="Previous page"
                    @click="toSendPage = Math.max(1, toSendPage - 1)"
                  >
                    <ChevronLeft :size="14" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="btn btn-sm"
                    :disabled="toSendPage >= toSendPageCount"
                    aria-label="Next page"
                    @click="toSendPage = Math.min(toSendPageCount, toSendPage + 1)"
                  >
                    <ChevronRight :size="14" aria-hidden="true" />
                  </button>
                </div>
                <div class="exam-row-actions">
                  <button
                    type="button"
                    class="btn btn-primary"
                    :disabled="syncBusy || !toSendTotal"
                    @click="runSyncPush"
                  >
                    <CloudUpload :size="15" aria-hidden="true" />
                    {{ syncBusy ? "Sending…" : "Send to Cloud" }}
                  </button>
                </div>
              </div>
            </article>
          </template>
        </section>
      </section>

      <!-- CANDIDATE PCS -->
      <section v-else-if="active === 'workstations'" class="stack exams-page">
        <header class="page-intro">
          <h1>Candidate computers</h1>
          <p class="lede">
            When a candidate computer joins the centre network, it shows up here automatically.
          </p>
        </header>

        <div class="block-head exams-roster-head">
          <h2>
            Connected PCs
            <span class="exams-tab-count">({{ workstations.length }})</span>
          </h2>
        </div>
        <p v-if="opsNotice" class="inline-ok">{{ opsNotice }}</p>

        <article v-if="workstations.length" class="exam-row">
          <div class="exam-candidate-list">
            <table class="exam-candidate-table exam-candidate-table-pcs">
              <thead>
                <tr>
                  <th>Computer</th>
                  <th>Status</th>
                  <th>Last seen</th>
                  <th>Exam</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="pc in workstations" :key="String(pc.id)">
                  <td>
                    <div class="exam-candidate-id">
                      <span class="exam-candidate-number">{{ pc.display_name || pc.device_id || "PC" }}</span>
                      <span class="exam-candidate-name mono">{{ pc.ip || "No address yet" }}</span>
                    </div>
                  </td>
                  <td>
                    <span
                      class="pill"
                      :class="
                        pc.status === 'online'
                          ? 'pill-ok'
                          : pc.status === 'busy'
                            ? 'pill-warn'
                            : 'pill-bad'
                      "
                    >
                      {{
                        pc.status === "online"
                          ? "Online"
                          : pc.status === "busy"
                            ? "In use"
                            : "Offline"
                      }}
                    </span>
                  </td>
                  <td class="pc-last-seen">{{ pc.last_seen_at || "—" }}</td>
                  <td>
                    <select
                      class="control exams-select pc-exam-select"
                      :value="pc.assigned_exam_id || ''"
                      :disabled="opsBusy"
                      @change="assignPc(String(pc.id), ($event.target as HTMLSelectElement).value || null)"
                    >
                      <option value="">Not assigned</option>
                      <option
                        v-for="exam in exams"
                        :key="String(exam.package_id)"
                        :value="String(exam.package_id)"
                      >
                        {{ exam.title }}
                      </option>
                    </select>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </article>
        <article v-else class="exam-row roster-empty">
          <div class="roster-empty-icon" aria-hidden="true">
            <Monitor :size="22" />
          </div>
          <div class="roster-empty-copy">
            <strong>No candidate PCs yet</strong>
            <p>They appear here automatically when candidate software connects to this centre.</p>
          </div>
        </article>
      </section>

      <!-- HARDWARE -->
      <section v-else-if="active === 'hardware'" class="stack">
        <article class="panel">
          <div class="panel-head">
            <h2>Exam monitoring</h2>
          </div>
          <p class="copy">
            When enabled, candidate workstations show a live webcam preview during the exam and
            capture at least five stills spaced across the paper duration for attendance.
          </p>
          <label class="setting-toggle">
            <input
              v-model="attendanceCameraEnabled"
              type="checkbox"
              :disabled="settingsBusy"
            />
            <span>
              <strong>Monitor candidates with webcam</strong>
              <em>{{ attendanceCameraEnabled ? "On — camera required on exam page" : "Off — camera hidden on exam page" }}</em>
            </span>
          </label>
          <div class="actions">
            <button
              type="button"
              class="btn btn-primary"
              :disabled="settingsBusy"
              @click="saveCentreSettings"
            >
              {{ settingsBusy ? "Saving…" : "Save setting" }}
            </button>
            <button type="button" class="btn" :disabled="settingsBusy" @click="loadCentreSettings">
              Reload
            </button>
          </div>
          <p v-if="settingsNotice" class="copy ok">{{ settingsNotice }}</p>
        </article>

        <article class="panel">
          <div class="panel-head">
            <h2>Add a device</h2>
          </div>
          <p class="copy">Record cameras and readers used at this centre. Capture itself comes later.</p>
          <div class="form-grid">
            <label>
              What kind of device?
              <select v-model="hwForm.kind">
                <option value="webcam">Webcam / camera</option>
                <option value="fingerprint">Fingerprint reader</option>
                <option value="smart_card">Smart card reader</option>
                <option value="qr_scanner">QR / barcode scanner</option>
              </select>
            </label>
            <label>
              Manufacturer
              <input v-model="hwForm.manufacturer" placeholder="Optional" />
            </label>
            <label>
              Model
              <input v-model="hwForm.model" placeholder="Optional" />
            </label>
            <label>
              Driver version
              <input v-model="hwForm.driver_version" placeholder="Optional" />
            </label>
          </div>
          <div class="actions">
            <button type="button" class="btn btn-primary" :disabled="opsBusy" @click="registerHardware">
              Save
            </button>
          </div>
          <p v-if="opsNotice" class="copy ok">{{ opsNotice }}</p>
        </article>

        <article class="panel">
          <div class="panel-head">
            <h2>Devices at this centre</h2>
            <button type="button" class="btn" :disabled="opsBusy" @click="loadOps">Refresh</button>
          </div>
          <div v-if="hardware.length" class="iface-list">
            <div v-for="dev in hardware" :key="String(dev.id)" class="iface">
              <div>
                <strong>{{
                  dev.kind === "webcam"
                    ? "Camera"
                    : dev.kind === "fingerprint"
                      ? "Fingerprint reader"
                      : dev.kind === "smart_card"
                        ? "Smart card reader"
                        : dev.kind === "qr_scanner"
                          ? "QR scanner"
                          : dev.kind
                }}</strong>
                <span class="pill pill-muted">{{ dev.status === "ok" ? "OK" : dev.status }}</span>
              </div>
              <p class="hint-line">
                {{ [dev.manufacturer, dev.model].filter(Boolean).join(" · ") || "No brand/model noted" }}
              </p>
              <button type="button" class="btn" :disabled="opsBusy" @click="diagnoseHardware(String(dev.id))">
                Mark as working
              </button>
            </div>
          </div>
          <p v-else class="copy empty-hint">No devices listed yet. Add one above if you use cameras or readers.</p>
        </article>
      </section>

      <!-- SOON -->
      <section v-else class="empty">
        <div class="icon-wrap">
          <component :is="activeNav.icon" :size="18" aria-hidden="true" />
        </div>
        <h2>{{ activeNav.label }}</h2>
        <p class="copy">{{ activeNav.blurb }}</p>
        <p class="meta">Coming in a later update</p>
      </section>
    </main>

    <aside v-if="showCentreRail" class="rail" aria-label="Centre details">
      <header class="rail-head">
        <div>
          <h2>{{ collegeName || venueName || "Centre" }}</h2>
          <p class="rail-cloud" :class="masterOnline ? 'is-online' : 'is-offline'">
            <span class="conn-dot" :class="masterOnline ? 'on' : 'off'" aria-hidden="true" />
            <span>
              {{
                masterOnline
                  ? "Cloud online"
                  : centreLinked
                    ? "Cloud offline"
                    : "Not linked yet"
              }}
            </span>
          </p>
        </div>
      </header>

      <template v-if="cloudCentre">
        <dl class="rail-facts">
          <div>
            <dt>Name</dt>
            <dd>{{ collegeName || "—" }}</dd>
          </div>
          <div v-if="collegeCode">
            <dt>College code</dt>
            <dd class="mono">{{ collegeCode }}</dd>
          </div>
          <div>
            <dt>Venue</dt>
            <dd>{{ venueName || "—" }}</dd>
          </div>
          <div>
            <dt>Venue code</dt>
            <dd class="mono">{{ cloudCentre.code || "—" }}</dd>
          </div>
          <div v-if="centreLocation">
            <dt>
              <MapPin :size="12" aria-hidden="true" />
              Location
            </dt>
            <dd>{{ centreLocation }}</dd>
          </div>
          <div v-if="centreType">
            <dt>Type</dt>
            <dd>{{ centreType }}</dd>
          </div>
          <div v-if="centreCapacity != null">
            <dt>Capacity</dt>
            <dd>{{ centreCapacity }}</dd>
          </div>
          <div>
            <dt>Status</dt>
            <dd>
              <span
                class="pill"
                :class="String(cloudCentre.status) === 'active' ? 'pill-ok' : 'pill-muted'"
              >
                {{ cloudCentre.status || "—" }}
              </span>
            </dd>
          </div>
        </dl>

        <div v-if="cloudServer" class="rail-block">
          <h3>Server</h3>
          <dl class="rail-facts compact">
            <div>
              <dt>Server code</dt>
              <dd class="mono">{{ cloudServer.server_code || "—" }}</dd>
            </div>
            <div>
              <dt>Client ID</dt>
              <dd class="mono select-all">{{ cloudServer.client_id || "—" }}</dd>
            </div>
            <div>
              <dt>Server status</dt>
              <dd>{{ cloudServer.status || "—" }}</dd>
            </div>
          </dl>
        </div>
      </template>

      <div v-else class="rail-empty">
        <KeyRound :size="22" aria-hidden="true" />
        <strong>{{ centreLinked ? "Confirming centre…" : "Not linked yet" }}</strong>
        <p>
          {{
            centreLinked
              ? "Cloud is offline or the login could not be verified. Examinations can still run offline."
              : "Open Link to Cloud and paste the client ID and secret to unlock Examinations."
          }}
        </p>
        <p v-if="centreLinked && localCentreName" class="rail-hall">Centre: {{ localCentreName }}</p>
        <button type="button" class="btn btn-primary" @click="openCentreLink">
          {{ centreLinked ? "Change login" : "Configure login" }}
        </button>
      </div>

      <div v-if="cloudCentre || centreLinked" class="rail-actions">
        <button type="button" class="btn" @click="openCentreLink">
          Change login
        </button>
        <button type="button" class="btn" :disabled="linkBusy" @click="requestClearCredentials">
          {{ linkBusy ? "Removing…" : "Remove login" }}
        </button>
      </div>
    </aside>

    <LinkCentrePanel
      v-if="showLinkPanel"
      :title="linkPanelTitle"
      :subtitle="linkPanelSubtitle"
      :form="linkForm"
      :busy="linkBusy"
      :notice="linkNotice"
      :can-cancel="centreLinked"
      @save="saveCredentials"
      @cancel="showLinkForm = false"
    />

    <ConfirmDialog
      v-if="showClearLoginConfirm"
      title="Remove Cloud login?"
      message="This removes the saved Cloud login from this computer. You will need to paste the client ID and secret again to download exams."
      confirm-label="Remove login"
      danger
      :busy="linkBusy"
      @confirm="confirmClearCredentials"
      @cancel="showClearLoginConfirm = false"
    />

    <ConfirmDialog
      v-if="showDownloadOverrideConfirm"
      title="Replace local exams?"
      :message="downloadOverrideMessage"
      :confirm-label="inProgressExamCount ? 'Replace anyway' : 'Download and replace'"
      danger
      :busy="syncBusy"
      @confirm="confirmDownloadOverride"
      @cancel="showDownloadOverrideConfirm = false"
    />

    <ConfirmDialog
      v-if="showCandidateActionConfirm"
      :title="candidateActionTitle"
      :message="candidateActionMessage"
      :confirm-label="candidateActionConfirmLabel"
      :danger="candidateActionKind === 'end' || candidateActionKind === 'restart'"
      :busy="candidateActionBusy"
      :prompt-label="candidateActionKind === 'adjust_time' ? 'Minutes (+/−)' : undefined"
      :prompt-type="candidateActionKind === 'adjust_time' ? 'number' : undefined"
      :prompt-value="candidateActionMinutes"
      prompt-placeholder="15"
      @update:prompt-value="candidateActionMinutes = $event"
      @confirm="confirmCandidateAction"
      @cancel="showCandidateActionConfirm = false"
    />

    <ConfirmDialog
      v-if="showRestartConfirm"
      title="Restart exam service?"
      message="Candidate PCs will briefly disconnect while the exam service restarts on this computer."
      confirm-label="Restart"
      danger
      :busy="restartBusy"
      @confirm="confirmRestartRuntime"
      @cancel="showRestartConfirm = false"
    />

    <DownloadProgressModal
      :open="showDownloadProgress"
      :progress="downloadProgress"
      :label="downloadProgressLabel"
      :detail="downloadProgressDetail"
      :done="downloadProgressDone"
      :failed="downloadProgressFailed"
      @close="closeDownloadProgress"
    />

    <DownloadProgressModal
      :open="showRuntimeProgress"
      :progress="runtimeProgress"
      :label="runtimeProgressLabel"
      :detail="runtimeProgressDetail"
      :done="runtimeProgressDone"
      :failed="runtimeProgressFailed"
      :working-title="runtimeProgressWorkingTitle"
      :done-title="runtimeProgressDoneTitle"
      :failed-title="runtimeProgressFailedTitle"
      :icon="Server"
      @close="closeRuntimeProgress"
    />
  </div>
</template>

<style scoped>
.setting-toggle {
  display: flex;
  align-items: flex-start;
  gap: 0.75rem;
  margin: 0.75rem 0 1rem;
  padding: 0.95rem 1.05rem;
  border: 1px solid var(--line);
  border-radius: var(--radius);
  background: var(--paper);
  box-shadow: var(--shadow);
  cursor: pointer;
  transition: border-color 160ms ease, background 160ms ease;
}
.setting-toggle:hover {
  border-color: var(--line-strong);
  background: color-mix(in srgb, var(--azure-50) 55%, var(--paper));
}
.setting-toggle input {
  margin-top: 0.2rem;
  width: 1.05rem;
  height: 1.05rem;
  accent-color: var(--azure);
}
.setting-toggle span {
  display: grid;
  gap: 0.2rem;
}
.setting-toggle strong {
  font-size: 0.95rem;
  font-weight: 650;
  color: var(--ink);
}
.setting-toggle em {
  font-style: normal;
  color: var(--muted);
  font-size: 0.85rem;
  line-height: 1.45;
}
.spin {
  animation: spin 0.8s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

@media (prefers-reduced-motion: reduce) {
  .spin {
    animation: none;
  }
}
</style>
