<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import {
  Archive,
  BarChart3,
  BookOpen,
  CalendarDays,
  Camera,
  Check,
  CheckCircle2,
  ChevronLeft,
  ChevronRight,
  CloudDownload,
  CloudUpload,
  Copy,
  HardDrive,
  KeyRound,
  LayoutDashboard,
  Monitor,
  EllipsisVertical,
  PenLine,
  RotateCcw,
  Search,
  Server,
  Settings,
  ShieldAlert,
  TriangleAlert,
  Users,
  Wifi,
  X,
} from "@lucide/vue";
import ConfirmDialog from "./components/ConfirmDialog.vue";
import DownloadProgressModal from "./components/DownloadProgressModal.vue";
import LinkCentrePanel from "./components/LinkCentrePanel.vue";
import UpdateGate from "./components/UpdateGate.vue";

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
    id: "hardware",
    label: "Settings",
    icon: Settings,
    blurb: "Centre preferences, cameras, and exam devices.",
  },
  {
    id: "logs",
    label: "Reports",
    icon: BarChart3,
    blurb: "Attendance, candidate PCs, incidents, and sync history for this centre.",
  },
  {
    id: "backup",
    label: "Backup",
    icon: Archive,
    blurb: "Operational centre state only — examination question packages are never archived.",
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
const examsTab = ref<"downloaded" | "tosend" | "incidents">("downloaded");
const rosterSearch = ref("");
const pcsFilter = ref<"all" | "online" | "busy" | "offline">("all");
const pcsExamFilter = ref("");
const pcsSearch = ref("");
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
const reportAttendance = ref<Array<Record<string, unknown>>>([]);
const reportAttendanceToday = ref(0);
const reportBusy = ref(false);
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
const incidents = ref<Array<Record<string, unknown>>>([]);
const incidentForm = ref({
  category: "other",
  description: "",
  candidate_number: "",
});
const incidentCategories = [
  { value: "workstation_disconnected", label: "Workstation disconnected" },
  { value: "client_closed", label: "Client closed unexpectedly" },
  { value: "camera_unavailable", label: "Camera unavailable" },
  { value: "exam_interrupted", label: "Examination interrupted" },
  { value: "assistance_requested", label: "Assistance requested" },
  { value: "unauthorized_activity", label: "Unauthorized activity" },
  { value: "other", label: "Other" },
] as const;
const attendanceCameraEnabled = ref(true);
const examFullscreenEnabled = ref(true);
const settingsBusy = ref(false);
const settingsNotice = ref("");
const opsBusy = ref(false);
const opsNotice = ref("");
const backupBusy = ref(false);
const backupNotice = ref("");
const backupStatus = ref<Record<string, unknown> | null>(null);
const backups = ref<Array<Record<string, unknown>>>([]);
const showBackupRestoreConfirm = ref(false);
const showBackupDeleteConfirm = ref(false);
const backupTargetId = ref("");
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
const centreLinked = computed(() => syncConfigured.value);
/** Dismissed Cloud login stays closed across status polls until the operator opens it again. */
const linkPromptDismissed = ref(false);
const showLinkPanel = computed(() => showLinkForm.value);
const linkPanelTitle = computed(() =>
  centreLinked.value ? "Update Cloud login" : "Link this centre to Cloud",
);
const linkPanelSubtitle = computed(() =>
  centreLinked.value
    ? "Paste new credentials if ICT rotates the Cloud login."
    : "Enter the 6-digit client number and the PIN set in Cloud. Close this to check the exam service first. Examinations stay locked until this centre is linked.",
);
const homeHeadline = computed(() => {
  if (!centreLinked.value) return "Link to Cloud to unlock exams";
  if (readinessAllRequiredOk.value) return "Centre is ready";
  return "Finish setup before exam day";
});
const homeGreeting = computed(() => {
  const hour = new Date().getHours();
  const part = hour < 12 ? "Good morning" : hour < 17 ? "Good afternoon" : "Good evening";
  const who = String(cloudCentreLabel.value || localCentreName.value || "").trim();
  return who ? `${part}, ${who}` : part;
});
const homeSupport = computed(() => {
  if (!centreLinked.value) {
    return "Paste the Cloud login to unlock exams, then download papers when Cloud is online.";
  }
  if (readinessAllRequiredOk.value) {
    return "Required readiness checks passed. Download papers — they are ready for candidates right away.";
  }
  return "Work through the readiness checks below before exam day.";
});
const homeGlanceMax = computed(() =>
  Math.max(
    1,
    candidatesWritingCount.value,
    onlinePcs.value,
    completedTodayCount.value,
    readyExamCount.value,
    exams.value.length || packageCount.value,
    openIncidentsCount.value,
  ),
);
const homeActivityBars = computed(() => [
  {
    id: "exams",
    label: "Exams",
    value: exams.value.length || packageCount.value,
    tone: "blue",
  },
  { id: "pcs", label: "PCs", value: onlinePcs.value, tone: "violet" },
  { id: "ready", label: "Ready", value: readyExamCount.value, tone: "green" },
  {
    id: "incidents",
    label: "Alerts",
    value: openIncidentsCount.value,
    tone: "orange",
  },
  {
    id: "writing",
    label: "Writing",
    value: candidatesWritingCount.value,
    tone: "sky",
  },
  {
    id: "done",
    label: "Done",
    value: completedTodayCount.value,
    tone: "indigo",
  },
]);
const networkHeadline = computed(() =>
  runtimeOk.value ? "Exam service running" : "Exam service stopped",
);
const networkSupport = computed(() => {
  if (!runtimeOk.value) {
    return "Opening Manager starts the exam service automatically. Use Start if it is still down.";
  }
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
const downloadedCandidateTotal = computed(() =>
  Object.values(examRosters.value).reduce((sum, rows) => sum + (rows?.length || 0), 0),
);
const liveOnSelectedExam = computed(
  () => selectedExamCandidatesAll.value.filter((row) => isLiveAttempt(row)).length,
);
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
  if (examsTab.value === "incidents") {
    loadIncidents({ quiet: true }).catch(() => {});
  }
});

function incidentCategoryLabel(value: unknown) {
  const raw = String(value || "");
  return incidentCategories.find((c) => c.value === raw)?.label || raw || "Incident";
}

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

function canUnlockSeat(_person: Record<string, unknown>) {
  return true;
}

function toggleCandidateActions(person: Record<string, unknown>) {
  const key = candidateRowKey(person);
  candidateActionMenuKey.value = candidateActionMenuKey.value === key ? "" : key;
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
  } else if (tab === "incidents") {
    loadIncidents({ quiet: true }).catch(() => {});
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
    "Local candidate attempts and submissions for kept exams will be cleared so candidates can sit again.",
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

const onlinePcs = computed(
  () => Number(opsOverview.value?.online_workstations ?? workstations.value.filter((w) => w.status === "online").length),
);
const busyPcs = computed(
  () => workstations.value.filter((w) => String(w.status || "") === "busy").length,
);
const offlinePcs = computed(
  () =>
    workstations.value.filter((w) => {
      const s = String(w.status || "");
      return s !== "online" && s !== "busy";
    }).length,
);
const pcsHeadline = computed(() => {
  if (!workstations.value.length) return "Waiting for candidate PCs";
  if (onlinePcs.value > 0) {
    return onlinePcs.value === 1
      ? "1 candidate PC online"
      : `${onlinePcs.value} candidate PCs online`;
  }
  if (busyPcs.value > 0) return "Candidate PCs in use";
  return "No candidate PCs online";
});
const pcsSupport = computed(() => {
  if (!runtimeOk.value) {
    return "Start the exam service, then open Candidate Client on hall computers.";
  }
  if (!workstations.value.length) {
    return "They appear here automatically when candidate software joins this centre.";
  }
  return "When a candidate signs in, this list shows their name and examination on that PC.";
});
function pcLiveExamId(pc: Record<string, unknown>): string {
  return String(pc.current_package_id || pc.assigned_exam_id || "");
}

const settingsFocus = ref<"cloud" | "monitoring" | "devices">("cloud");
const settingsHeadline = computed(() => {
  if (!centreLinked.value) return "Link this centre to Cloud";
  if (masterOnline.value) return "Centre linked to Cloud";
  return "Cloud login saved — offline";
});
const settingsSupport = computed(() => {
  if (!centreLinked.value) {
    return "Paste the Cloud login to unlock examinations, then set how candidate PCs behave in the hall.";
  }
  if (!masterOnline.value) {
    return "Credentials are saved. Cloud is offline — exams already on this centre still run.";
  }
  return "Cloud identity, exam monitoring, and devices for this venue.";
});
const settingsCloudLabel = computed(() => {
  if (!centreLinked.value) return "Not linked";
  return masterOnline.value ? "Online" : "Offline";
});
const settingsMonitoringLabel = computed(() => {
  const cam = attendanceCameraEnabled.value;
  const full = examFullscreenEnabled.value;
  if (cam && full) return "Both on";
  if (cam) return "Webcam";
  if (full) return "Fullscreen";
  return "Off";
});
function hardwareKindLabel(kind: unknown): string {
  switch (String(kind || "")) {
    case "webcam":
      return "Camera";
    case "fingerprint":
      return "Fingerprint reader";
    case "smart_card":
      return "Smart card reader";
    case "qr_scanner":
      return "QR scanner";
    default:
      return String(kind || "Device");
  }
}

const reportsFocus = ref<"attendance" | "pcs" | "incidents" | "sync">("attendance");
const reportsHeadline = computed(() => {
  if (candidatesWritingCount.value > 0) {
    return candidatesWritingCount.value === 1
      ? "1 candidate writing now"
      : `${candidatesWritingCount.value} candidates writing now`;
  }
  if (busyPcs.value > 0) {
    return busyPcs.value === 1 ? "1 candidate PC signed in" : `${busyPcs.value} candidate PCs signed in`;
  }
  if (reportAttendanceToday.value > 0) {
    return reportAttendanceToday.value === 1
      ? "1 check-in today"
      : `${reportAttendanceToday.value} check-ins today`;
  }
  if (openIncidentsCount.value > 0) {
    return openIncidentsCount.value === 1
      ? "1 open incident"
      : `${openIncidentsCount.value} open incidents`;
  }
  if (onlinePcs.value > 0) return "Hall is quiet — PCs online";
  return "No activity reported yet";
});
const reportsSupport = computed(() => {
  if (!runtimeOk.value) {
    return "Start the exam service to load attendance, candidate PCs, incidents, and sync history.";
  }
  return "Attendance, live candidate PCs, incidents, and sync for this venue.";
});

function openReportsPcs() {
  void selectNav("logs", { reportsFocus: "pcs" });
}
const reportIncidents = computed(() =>
  incidents.value.slice().sort((a, b) => {
    const ao = String(a.status || "") === "open" ? 0 : 1;
    const bo = String(b.status || "") === "open" ? 0 : 1;
    if (ao !== bo) return ao - bo;
    return String(b.created_at || "").localeCompare(String(a.created_at || ""));
  }),
);
const filteredWorkstations = computed(() => {
  const needle = pcsSearch.value.trim().toLowerCase();
  const examId = pcsExamFilter.value;
  return workstations.value.filter((pc) => {
    const status = String(pc.status || "");
    if (pcsFilter.value === "online" && status !== "online") return false;
    if (pcsFilter.value === "busy" && status !== "busy") return false;
    if (pcsFilter.value === "offline" && (status === "online" || status === "busy")) return false;
    const liveExam = pcLiveExamId(pc);
    if (examId && liveExam !== examId) return false;
    if (!needle) return true;
    const hay = [
      pc.display_name,
      pc.device_id,
      pc.ip,
      pc.current_candidate_number,
      pc.current_candidate_name,
      liveExam,
      examTitleFor(liveExam || null),
      status,
    ]
      .map((v) => String(v || "").toLowerCase())
      .join(" ");
    return needle.split(/\s+/).filter(Boolean).every((part) => hay.includes(part));
  });
});
const openIncidentsCount = computed(() => Number(opsOverview.value?.open_incidents ?? 0));
const candidatesWritingCount = computed(() => Number(opsOverview.value?.candidates_writing ?? 0));
const completedTodayCount = computed(() => Number(opsOverview.value?.completed_today ?? 0));
const openIncidentsForExam = computed(() =>
  incidents.value.filter((inc) => String(inc.status || "") === "open"),
);
const joinAddressSet = computed(() => studentIp.value !== "—" && String(studentIp.value).trim() !== "");
const networkReachable = computed(
  () => paths.value?.cbt_lan?.reachable === true || joinAddressSet.value,
);

const readinessChecks = computed(() => [
  {
    id: "cloud",
    label: !centreLinked.value
      ? "Cloud login not configured"
      : masterOnline.value
        ? "Cloud connected"
        : "Cloud offline",
    detail: !centreLinked.value
      ? "Paste the Cloud client ID and secret to unlock exams"
      : masterOnline.value
        ? "Login saved — download and send are available"
        : "Login saved — local exams still run; sync when Cloud returns",
    ok: centreLinked.value && masterOnline.value,
    soft: centreLinked.value && !masterOnline.value,
  },
  {
    id: "service",
    label: "Exam service is running",
    detail: runtimeOk.value
      ? `Uptime ${uptimeLabel.value}`
      : "Manager starts the exam service automatically on open",
    ok: runtimeOk.value,
  },
  {
    id: "database",
    label: "Centre database is healthy",
    detail: dbOk.value
      ? "Local store is responding"
      : "The centre database is a local file started with the exam service",
    ok: dbOk.value,
  },
  {
    id: "network",
    label: "Centre network is ready",
    detail: networkReachable.value
      ? "Candidate PCs can reach this centre"
      : "Validate network settings before exam day",
    ok: networkReachable.value,
  },
  {
    id: "join",
    label: "Candidate join address set",
    detail: joinAddressSet.value ? String(studentIp.value) : "Set the LAN address candidates use to join",
    ok: joinAddressSet.value,
  },
  {
    id: "exams",
    label: "Examinations downloaded",
    detail:
      readyExamCount.value > 0
        ? `${readyExamCount.value} ready for candidates`
        : exams.value.length
          ? "Papers are local but not marked ready"
          : "Download exams when Cloud is online",
    ok: readyExamCount.value > 0 || exams.value.length > 0,
  },
]);

const readinessPassed = computed(() => readinessChecks.value.filter((c) => c.ok).length);
const readinessRequiredPassed = computed(
  () => readinessChecks.value.filter((c) => !c.soft && c.ok).length,
);
const readinessRequiredTotal = computed(
  () => readinessChecks.value.filter((c) => !c.soft).length,
);
const readinessAllRequiredOk = computed(
  () => readinessRequiredPassed.value === readinessRequiredTotal.value,
);
function resolveReadiness(id: string) {
  if (id === "cloud" || id === "exams") {
    if (!centreLinked.value) openCentreLink();
    else if (id === "exams") openExamsOrLink();
    else selectNav("hardware");
    return;
  }
  if (id === "service" || id === "network" || id === "join") {
    selectNav("runtime");
    return;
  }
  if (id === "database") selectNav("runtime");
}

function openCentreLink() {
  linkPromptDismissed.value = false;
  showLinkForm.value = true;
  loadCredentials({ force: true }).catch(() => {});
}

function dismissLinkPanel() {
  if (linkBusy.value) return;
  showLinkForm.value = false;
  if (!centreLinked.value) linkPromptDismissed.value = true;
}

function openExamsOrLink() {
  if (!centreLinked.value) {
    openCentreLink();
    active.value = "overview";
    return;
  }
  selectNav("exams");
}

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
    if (!creds.configured && !linkPromptDismissed.value) {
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
      error.value = "Enter the centre PIN.";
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
    linkPromptDismissed.value = false;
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
  void runSyncPull(false);
}

async function confirmDownloadOverride() {
  showDownloadOverrideConfirm.value = false;
  // Replace path: clear local attempt/submit evidence so candidates can re-login.
  await runSyncPull(true);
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

async function runSyncPull(resetAttempts = false) {
  syncBusy.value = true;
  error.value = "";
  beginDownloadProgress();
  try {
    const result = await invoke<Record<string, unknown>>("sync_pull", {
      resetAttempts,
    });
    const packages =
      Number(result.packages_verified || 0) + Number(result.packages_ensured || 0);
    const offered = Number(result.packages_offered || 0);
    const removed = Number(result.packages_removed || 0);
    const kept = Number(result.packages_kept || 0);
    const roster = Number(result.roster_candidates || 0);
    const attemptsReset = Number(result.attempts_reset_packages || 0);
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
    if (attemptsReset > 0) {
      detailBits.push(
        `Cleared local attempts on ${attemptsReset} exam${attemptsReset === 1 ? "" : "s"} so candidates can sit again.`,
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

async function loadReports(opts?: { quiet?: boolean }) {
  const quiet = opts?.quiet === true;
  if (!quiet) reportBusy.value = true;
  try {
    const [att, hist, ov, ws, inc] = await Promise.all([
      invoke<Record<string, unknown>>("attendance_list", { examId: null }),
      invoke<Record<string, unknown>>("sync_history"),
      invoke<Record<string, unknown>>("ops_overview"),
      invoke<Record<string, unknown>>("workstations_list"),
      invoke<Record<string, unknown>>("incidents_list", {
        examId: null,
        status: null,
      }),
    ]);
    reportAttendance.value = (att.data as Array<Record<string, unknown>>) || [];
    reportAttendanceToday.value = Number(att.today_count ?? 0);
    syncHistory.value = (hist.data as Array<Record<string, unknown>>) || [];
    opsOverview.value = ov;
    workstations.value = (ws.data as Array<Record<string, unknown>>) || [];
    incidents.value = (inc.data as Array<Record<string, unknown>>) || [];
  } catch (e) {
    if (!quiet) error.value = String(e);
  } finally {
    if (!quiet) reportBusy.value = false;
  }
}

function downloadCsv(filename: string, headers: string[], rows: string[][]) {
  const esc = (v: string) => {
    if (/[",\n]/.test(v)) return `"${v.replace(/"/g, '""')}"`;
    return v;
  };
  const lines = [headers.map(esc).join(",")].concat(
    rows.map((r) => r.map((c) => esc(String(c ?? ""))).join(",")),
  );
  const blob = new Blob([lines.join("\n")], { type: "text/csv;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
}

function exportAttendanceCsv() {
  downloadCsv(
    "centre-attendance.csv",
    ["candidate_number", "exam_id", "checked_in_at", "method"],
    reportAttendance.value.map((r) => [
      String(r.candidate_number ?? ""),
      String(r.exam_id ?? ""),
      String(r.checked_in_at ?? r.created_at ?? ""),
      String(r.method ?? r.source ?? ""),
    ]),
  );
}

function exportSyncHistoryCsv() {
  downloadCsv(
    "centre-sync-history.csv",
    ["at", "action", "detail", "ok"],
    syncHistory.value.map((r) => [
      String(r.at ?? r.created_at ?? ""),
      String(r.action ?? r.kind ?? ""),
      String(r.detail ?? r.message ?? ""),
      String(r.ok ?? r.success ?? ""),
    ]),
  );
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
    if (active.value === "exams" && examsTab.value === "incidents") {
      await loadIncidents({ quiet: true }).catch(() => {});
    }
    if (active.value === "hardware") {
      await loadCentreSettings({ quiet: true }).catch(() => {});
    }
  } catch (e) {
    if (!quiet) error.value = String(e);
  } finally {
    if (!quiet) opsBusy.value = false;
  }
}

async function loadIncidents(opts?: { quiet?: boolean }) {
  const quiet = opts?.quiet === true;
  const examId = selectedExamId.value;
  if (!examId) {
    incidents.value = [];
    return;
  }
  if (!quiet) opsBusy.value = true;
  try {
    const payload = await invoke<Record<string, unknown>>("incidents_list", {
      examId,
      status: null,
    });
    incidents.value = (payload.data as Array<Record<string, unknown>>) || [];
  } catch (e) {
    if (!quiet) error.value = String(e);
  } finally {
    if (!quiet) opsBusy.value = false;
  }
}

async function logIncident() {
  const examId = selectedExamId.value;
  if (!examId) {
    error.value = "Select an examination first.";
    return;
  }
  const category = incidentForm.value.category.trim();
  if (!category) {
    error.value = "Choose an incident category.";
    return;
  }
  opsBusy.value = true;
  error.value = "";
  try {
    await invoke("incidents_create", {
      body: {
        exam_id: examId,
        category,
        description: incidentForm.value.description.trim() || null,
        candidate_number: incidentForm.value.candidate_number.trim() || null,
      },
    });
    incidentForm.value.description = "";
    incidentForm.value.candidate_number = "";
    opsNotice.value = "Incident logged.";
    await Promise.all([loadIncidents({ quiet: true }), loadOps({ quiet: true })]);
  } catch (e) {
    error.value = String(e);
  } finally {
    opsBusy.value = false;
  }
}

async function resolveIncident(incidentId: string) {
  if (!incidentId) return;
  opsBusy.value = true;
  error.value = "";
  try {
    await invoke("incidents_resolve", {
      incidentId,
      resolutionNotes: null,
      resolvedBy: null,
    });
    opsNotice.value = "Incident resolved.";
    await Promise.all([loadIncidents({ quiet: true }), loadOps({ quiet: true })]);
  } catch (e) {
    error.value = String(e);
  } finally {
    opsBusy.value = false;
  }
}

function formatBackupBytes(n: unknown): string {
  const bytes = Number(n ?? 0);
  if (!Number.isFinite(bytes) || bytes <= 0) return "—";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function formatBackupWhen(raw: unknown): { primary: string; secondary: string } {
  const value = String(raw || "").trim();
  if (!value) return { primary: "—", secondary: "" };
  const d = new Date(value);
  if (Number.isNaN(d.getTime())) return { primary: value, secondary: "" };
  const primary = d.toLocaleString(undefined, {
    day: "2-digit",
    month: "short",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
  const secondary = d.toLocaleString(undefined, {
    weekday: "short",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
  return { primary, secondary };
}

const backupRows = computed(() =>
  backups.value.map((row) => {
    const when = formatBackupWhen(row.created_at);
    return {
      id: String(row.id || ""),
      bytes: row.bytes,
      tables: row.tables,
      notes: row.notes,
      whenPrimary: when.primary,
      whenSecondary: when.secondary,
    };
  }),
);

const backupHeadline = computed(() => {
  const count = backups.value.length;
  if (count === 0) return "No backups yet";
  if (count === 1) return "1 operational backup";
  return `${count} operational backups`;
});

const backupSupport = computed(() => {
  if (!runtimeOk.value) {
    return "Start the exam service to create or restore operational backups.";
  }
  if (candidatesWritingCount.value > 0) {
    return "Backup and restore are blocked while candidates are still writing.";
  }
  return "Saves centre ops data and attendance photos. Question papers are never included — re-download from Cloud after restore.";
});

async function loadBackup(opts?: { quiet?: boolean }) {
  const quiet = opts?.quiet === true;
  if (!quiet) backupBusy.value = true;
  try {
    const [statusPayload, listPayload] = await Promise.all([
      invoke<Record<string, unknown>>("backup_status"),
      invoke<Record<string, unknown>>("backup_list"),
    ]);
    backupStatus.value =
      (statusPayload.data as Record<string, unknown>) || statusPayload;
    backups.value =
      (listPayload.data as Array<Record<string, unknown>>) || [];
    if (!quiet) backupNotice.value = "";
  } catch (e) {
    if (!quiet) error.value = String(e);
  } finally {
    if (!quiet) backupBusy.value = false;
  }
}

async function createBackup() {
  if (candidatesWritingCount.value > 0) {
    error.value = "Cannot create a backup while candidates are still writing.";
    return;
  }
  backupBusy.value = true;
  backupNotice.value = "";
  error.value = "";
  try {
    await invoke("backup_create", { notes: null });
    backupNotice.value =
      "Backup created. Examination question packages were excluded by design.";
    await loadBackup({ quiet: true });
  } catch (e) {
    error.value = String(e);
  } finally {
    backupBusy.value = false;
  }
}

function askRestoreBackup(id: string) {
  backupTargetId.value = id;
  showBackupRestoreConfirm.value = true;
}

function askDeleteBackup(id: string) {
  backupTargetId.value = id;
  showBackupDeleteConfirm.value = true;
}

async function confirmRestoreBackup() {
  const id = backupTargetId.value;
  if (!id) return;
  backupBusy.value = true;
  backupNotice.value = "";
  error.value = "";
  try {
    const payload = await invoke<Record<string, unknown>>("backup_restore", { id });
    const data = (payload.data as Record<string, unknown>) || payload;
    const next = String(data.next_step || "");
    backupNotice.value = next
      ? `Restore finished. ${next}`
      : "Restore finished. Re-download examinations from Cloud.";
    showBackupRestoreConfirm.value = false;
    backupTargetId.value = "";
    await Promise.all([
      loadBackup({ quiet: true }),
      loadOps({ quiet: true }).catch(() => {}),
      loadSync({ quiet: true }).catch(() => {}),
    ]);
  } catch (e) {
    error.value = String(e);
  } finally {
    backupBusy.value = false;
  }
}

async function confirmDeleteBackup() {
  const id = backupTargetId.value;
  if (!id) return;
  backupBusy.value = true;
  backupNotice.value = "";
  error.value = "";
  try {
    await invoke("backup_delete", { id });
    backupNotice.value = "Backup deleted.";
    showBackupDeleteConfirm.value = false;
    backupTargetId.value = "";
    await loadBackup({ quiet: true });
  } catch (e) {
    error.value = String(e);
  } finally {
    backupBusy.value = false;
  }
}

async function loadCentreSettings(opts?: { quiet?: boolean }) {
  const quiet = opts?.quiet === true;
  if (!quiet) settingsBusy.value = true;
  try {
    const payload = await invoke<Record<string, unknown>>("centre_settings_get");
    const data = (payload.data as Record<string, unknown>) || payload;
    // Explicit true only — avoids treating missing/odd payloads as "on" incorrectly.
    attendanceCameraEnabled.value = data.attendance_camera_enabled === true;
    examFullscreenEnabled.value =
      data.exam_fullscreen_enabled == null
        ? true
        : data.exam_fullscreen_enabled === true;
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
  const camera = attendanceCameraEnabled.value === true;
  const fullscreen = examFullscreenEnabled.value === true;
  try {
    const payload = await invoke<Record<string, unknown>>("centre_settings_put", {
      body: {
        attendance_camera_enabled: camera,
        exam_fullscreen_enabled: fullscreen,
      },
    });
    const data = (payload.data as Record<string, unknown>) || payload;
    // Trust server response; only treat explicit true as on.
    attendanceCameraEnabled.value = data.attendance_camera_enabled === true;
    examFullscreenEnabled.value = data.exam_fullscreen_enabled === true;
    if (attendanceCameraEnabled.value !== camera || examFullscreenEnabled.value !== fullscreen) {
      error.value =
        "Settings were saved, but the server returned different values. Click Reload and try again.";
    }
    const bits: string[] = [];
    bits.push(
      attendanceCameraEnabled.value
        ? "Webcam monitoring on"
        : "Webcam monitoring off",
    );
    bits.push(
      examFullscreenEnabled.value
        ? "Fullscreen exam on"
        : "Fullscreen exam off",
    );
    settingsNotice.value = `Saved · ${bits.join(" · ")}. Candidates pick this up on the next exam start.`;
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
      if (["exams", "hardware", "overview", "logs"].includes(active.value)) {
        if (active.value === "logs") loadReports({ quiet: true }).catch(() => {});
        else loadOps({ quiet: true }).catch(() => {});
      }
    };
  } catch {
    /* polling via refresh covers offline WS */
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

async function ensureCentreStackOnLaunch() {
  beginRuntimeProgress("start");
  runtimeProgressLabel.value = "Preparing exam service…";
  runtimeProgressDetail.value = "Starting local database and Runtime if needed.";
  try {
    const result = await invoke<Record<string, unknown>>("ensure_centre_stack");
    if (result.already_running || result.ok) {
      const up = result.already_running
        ? true
        : await waitForRuntime(5000);
      if (up || result.ok) {
        finishRuntimeProgress(
          true,
          "Exam service is ready",
          "Link Cloud and download exams when you are ready.",
        );
        await refresh({ silent: true });
        setTimeout(() => {
          if (runtimeProgressDone.value) showRuntimeProgress.value = false;
        }, 1600);
        return;
      }
    }
    finishRuntimeProgress(
      false,
      "Exam service needs attention",
      "Use Start on Server & network, or reinstall Centre Manager.",
    );
  } catch (e) {
    finishRuntimeProgress(false, "Could not prepare exam service", String(e));
  }
}

async function startRuntime() {
  restartBusy.value = true;
  restartNotice.value = "";
  error.value = "";
  beginRuntimeProgress("start");
  try {
    const result = await invoke<Record<string, unknown>>("ensure_centre_stack");
    if (result.already_running) {
      finishRuntimeProgress(true, "Exam service is already running", "No restart was needed.");
      restartNotice.value = "Exam service is already running.";
      await refresh();
      return;
    }
    runtimeProgressLabel.value = "Waiting for health check…";
    runtimeProgressDetail.value = "Confirming the service answers on this machine.";
    const up =
      result.ok === true ? true : await waitForRuntime(30000);
    if (up) {
      finishRuntimeProgress(true, "Exam service is running", "Candidate PCs can join from the centre network.");
      restartNotice.value = "Exam service is running.";
      await refresh();
    } else {
      finishRuntimeProgress(
        false,
        "Service did not come up in time",
        "Check ProgramData\\CBT\\centre\\logs, or reinstall Centre Manager.",
      );
      error.value =
        "Start was requested, but the exam service did not come up in time. Check logs under ProgramData\\CBT\\centre\\logs.";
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
      ["overview", "exams", "hardware"].includes(active.value)
    ) {
      await loadOps({ quiet: silent }).catch(() => {});
    }
    if (active.value === "logs") {
      await loadReports({ quiet: true }).catch(() => {});
    }
    if (active.value === "backup") {
      await loadBackup({ quiet: true }).catch(() => {});
    }
  } finally {
    if (!silent) {
      refreshing.value = false;
    }
  }
}

async function selectNav(
  id: NavId,
  opts?: { reportsFocus?: "attendance" | "pcs" | "incidents" | "sync" },
) {
  if (id === "workstations") {
    id = "logs";
    opts = { ...opts, reportsFocus: opts?.reportsFocus ?? "pcs" };
  }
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
  if (["hardware", "overview"].includes(id)) await loadOps();
  if (id === "hardware") {
    settingsFocus.value = "cloud";
    await loadCentreSettings({ quiet: true }).catch(() => {});
  }
  if (id === "logs") {
    reportsFocus.value = opts?.reportsFocus ?? "attendance";
    await loadReports();
  }
  if (id === "backup") {
    await loadOps({ quiet: true }).catch(() => {});
    await loadBackup();
  }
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
  // All-in-one: bring up Runtime (+ portable DB) automatically before Cloud/download UX.
  if (!runtimeOk.value) {
    await ensureCentreStackOnLaunch();
  }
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
  <div class="shell">
    <UpdateGate />
    <aside class="side">
      <div class="brand">
        <span class="mark">CBT</span>
        <div>
          <strong>Centre Manager</strong>
          <p>Exam centre control</p>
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

      <div class="side-ready" :class="readinessAllRequiredOk ? 'is-ok' : 'is-warn'">
        <div class="side-ready-icon" aria-hidden="true">
          <Monitor :size="16" stroke-width="2.2" />
        </div>
        <div class="side-ready-copy">
          <strong>{{ readinessAllRequiredOk ? "Centre ready" : "Setup needed" }}</strong>
          <span>
            {{
              readinessAllRequiredOk
                ? "Critical systems look operational."
                : `${readinessRequiredPassed}/${readinessRequiredTotal} required checks passed.`
            }}
          </span>
        </div>
        <CheckCircle2
          v-if="readinessAllRequiredOk"
          class="side-ready-badge"
          :size="16"
          aria-hidden="true"
        />
      </div>
    </aside>

    <main class="main">
      <header class="top">
        <div
          v-if="
            active !== 'overview' &&
            active !== 'runtime' &&
            active !== 'exams' &&
            active !== 'hardware' &&
            active !== 'logs' &&
            active !== 'backup'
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
      <section v-if="active === 'overview'" class="home-dash">
        <header class="home-hero">
          <div class="home-hero-copy">
            <p class="home-greeting">{{ homeGreeting }}</p>
            <h1>
              {{ homeHeadline }}
              <CheckCircle2
                v-if="readinessAllRequiredOk"
                class="home-hero-check"
                :size="28"
                aria-hidden="true"
              />
            </h1>
            <p class="home-hero-lede">{{ homeSupport }}</p>
            <div class="home-hero-actions">
              <button
                v-if="!centreLinked"
                type="button"
                class="btn btn-primary"
                @click="openCentreLink"
              >
                <KeyRound :size="15" aria-hidden="true" />
                Configure login
              </button>
              <div class="home-hero-join" :class="{ 'is-ready': joinAddressSet }">
                <div class="home-hero-join-copy">
                  <span>Hall join address</span>
                  <strong class="mono">{{ studentIp || "Not set" }}</strong>
                </div>
                <button
                  type="button"
                  class="btn"
                  title="Copy join address"
                  :disabled="!joinAddressSet"
                  @click="copyJoinAddress"
                >
                  <Copy :size="15" aria-hidden="true" />
                  {{ copyNotice || "Copy" }}
                </button>
              </div>
            </div>
          </div>
          <div class="home-hero-art" aria-hidden="true">
            <img
              class="home-hero-img"
              src="/illustrations/overview-hero-ready.png"
              alt=""
              width="420"
              height="236"
            />
          </div>
        </header>

        <div class="home-metrics">
          <button type="button" class="home-metric tone-blue" @click="selectNav('exams')">
            <span class="home-metric-icon"><BookOpen :size="16" /></span>
            <strong>{{ exams.length || packageCount }}</strong>
            <span>Exams</span>
          </button>
          <button type="button" class="home-metric tone-violet" @click="openReportsPcs()">
            <span class="home-metric-icon"><Monitor :size="16" /></span>
            <strong>{{ onlinePcs }}</strong>
            <span>Online</span>
          </button>
          <button type="button" class="home-metric tone-green" @click="selectNav('exams')">
            <span class="home-metric-icon"><CheckCircle2 :size="16" /></span>
            <strong>{{ readyExamCount }}</strong>
            <span>Ready</span>
          </button>
          <button
            type="button"
            class="home-metric tone-orange"
            @click="selectNav('logs')"
          >
            <span class="home-metric-icon"><TriangleAlert :size="16" /></span>
            <strong>{{ openIncidentsCount }}</strong>
            <span>Incidents</span>
          </button>
          <button type="button" class="home-metric tone-sky" @click="openReportsPcs()">
            <span class="home-metric-icon"><PenLine :size="16" /></span>
            <strong>{{ candidatesWritingCount }}</strong>
            <span>Writing</span>
          </button>
          <button type="button" class="home-metric tone-indigo" @click="selectNav('logs')">
            <span class="home-metric-icon"><Check :size="16" stroke-width="2.6" /></span>
            <strong>{{ completedTodayCount }}</strong>
            <span>Completed</span>
          </button>
        </div>

        <div class="home-grid">
          <section class="home-panel compact">
            <div class="home-panel-head">
              <h2>Readiness checks</h2>
              <span class="pill" :class="readinessAllRequiredOk ? 'pill-ok' : 'pill-warn'">
                {{ readinessPassed }}/{{ readinessChecks.length }} passed
              </span>
            </div>
            <ul class="home-status-list">
              <li
                v-for="item in readinessChecks"
                :key="item.id"
                class="home-status-row"
                :class="{ clickable: true }"
                role="button"
                tabindex="0"
                :title="item.detail"
                @click="resolveReadiness(item.id)"
                @keydown.enter.prevent="resolveReadiness(item.id)"
                @keydown.space.prevent="resolveReadiness(item.id)"
              >
                <span>{{ item.label }}</span>
                <em
                  :class="item.ok ? 'ok' : item.soft ? 'warn' : 'bad'"
                >
                  {{ item.ok ? "Healthy" : item.soft ? "Offline" : "Fix" }}
                </em>
              </li>
            </ul>
          </section>

          <section class="home-panel">
            <div class="home-panel-head">
              <h2>Today's activity</h2>
              <span class="home-panel-meta">Hall pulse</span>
            </div>
            <div class="home-bars" role="img" :aria-label="`Activity chart, max ${homeGlanceMax}`">
              <div
                v-for="bar in homeActivityBars"
                :key="bar.id"
                class="home-bar"
              >
                <div class="home-bar-track">
                  <i
                    :class="bar.tone"
                    :style="{ height: `${Math.max(8, (bar.value / homeGlanceMax) * 100)}%` }"
                  />
                </div>
                <strong>{{ bar.value }}</strong>
                <span>{{ bar.label }}</span>
              </div>
            </div>

            <div class="home-panel-head home-panel-subhead">
              <h3>Quick actions</h3>
            </div>
            <div class="home-quick">
              <button type="button" @click="requestDownload">
                <CloudDownload :size="18" aria-hidden="true" />
                <span>Get exams</span>
              </button>
              <button type="button" @click="selectNav('exams')">
                <BookOpen :size="18" aria-hidden="true" />
                <span>Exams</span>
              </button>
              <button type="button" @click="selectNav('runtime')">
                <Wifi :size="18" aria-hidden="true" />
                <span>Network</span>
              </button>
              <button type="button" @click="openReportsPcs()">
                <Monitor :size="18" aria-hidden="true" />
                <span>PCs</span>
              </button>
            </div>
          </section>

        </div>
      </section>

      <!-- SERVER & NETWORK -->
      <section v-else-if="active === 'runtime'" class="network-dash">
        <header class="home-hero network-hero">
          <div class="home-hero-copy">
            <p class="home-greeting">Server & network</p>
            <h1>
              {{ networkHeadline }}
              <CheckCircle2
                v-if="runtimeOk"
                class="home-hero-check"
                :size="28"
                aria-hidden="true"
              />
            </h1>
            <p class="home-hero-lede">{{ networkSupport }}</p>
            <p v-if="restartNotice" class="inline-ok">{{ restartNotice }}</p>
            <div class="home-hero-actions">
              <button
                v-if="!runtimeOk"
                type="button"
                class="btn btn-primary"
                :disabled="restartBusy"
                @click="startRuntime"
              >
                <RotateCcw :size="15" :class="{ spin: restartBusy }" aria-hidden="true" />
                {{ restartBusy ? "Starting…" : "Start service" }}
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
          <div class="home-hero-art" aria-hidden="true">
            <div class="network-hero-stage">
              <Server :size="42" stroke-width="1.7" />
              <span class="home-hero-stage-check" :class="{ off: !runtimeOk }">
                <Check v-if="runtimeOk" :size="16" stroke-width="3" />
                <X v-else :size="14" stroke-width="3" />
              </span>
            </div>
          </div>
        </header>

        <div class="home-metrics network-metrics">
          <div class="home-metric" :class="runtimeOk ? 'tone-green' : 'tone-orange'">
            <span class="home-metric-icon">
              <Server :size="16" />
            </span>
            <strong>{{ runtimeOk ? "Up" : "Down" }}</strong>
            <span>Service</span>
          </div>
          <div class="home-metric tone-blue">
            <span class="home-metric-icon">
              <RotateCcw :size="16" />
            </span>
            <strong>{{ runtimeOk ? uptimeLabel : "—" }}</strong>
            <span>Uptime</span>
          </div>
          <div class="home-metric tone-sky">
            <span class="home-metric-icon">
              <CloudDownload :size="16" />
            </span>
            <strong class="mono">{{ internetIp }}</strong>
            <span>Cloud</span>
          </div>
          <div class="home-metric tone-violet">
            <span class="home-metric-icon">
              <Wifi :size="16" />
            </span>
            <strong class="mono">{{ studentIp }}</strong>
            <span>Centre</span>
          </div>
        </div>

        <div class="home-grid network-grid">
          <section class="home-panel">
            <div class="home-panel-head">
              <h2>How candidates join</h2>
              <span class="pill" :class="discovery ? 'pill-ok' : 'pill-bad'">
                {{ discovery ? "Ready" : "Not ready" }}
              </span>
            </div>
            <template v-if="discovery">
              <ul class="home-status-list network-join-list">
                <li>
                  <span>Centre name</span>
                  <em class="ok plain">{{ joinHallName }}</em>
                </li>
                <li class="network-join-copy">
                  <div>
                    <span>Browser URL</span>
                    <strong class="mono select-all">{{ joinManualUrl || "—" }}</strong>
                  </div>
                  <button
                    type="button"
                    class="btn"
                    title="Copy browser URL"
                    :disabled="!joinManualUrl"
                    @click="copyJoinUrl"
                  >
                    <Copy :size="14" aria-hidden="true" />
                    Copy
                  </button>
                </li>
                <li class="network-join-copy">
                  <div>
                    <span>Safety code</span>
                    <strong class="mono select-all">{{ joinSafetyCode || "—" }}</strong>
                  </div>
                  <button
                    type="button"
                    class="btn"
                    title="Copy safety code"
                    :disabled="!joinSafetyCode"
                    @click="copySafetyCode"
                  >
                    <Copy :size="14" aria-hidden="true" />
                    Copy
                  </button>
                </li>
              </ul>
              <p class="network-note">
                Compare this safety code with candidate screens before the exam.
              </p>
            </template>
            <p v-else class="network-note">
              {{
                runtimeOk
                  ? "Waiting for join details from the exam service…"
                  : "Start the exam service to get the join URL."
              }}
            </p>
          </section>

          <section class="home-panel">
            <div class="home-panel-head">
              <h2>Network paths</h2>
            </div>
            <ul class="home-status-list">
              <li>
                <span>Cloud interface</span>
                <em :class="paths?.internet?.interface ? 'ok' : 'warn'">
                  {{ paths?.internet?.interface || "Checking…" }}
                </em>
              </li>
              <li>
                <span>Centre interface</span>
                <em :class="paths?.cbt_lan?.interface ? 'ok' : 'warn'">
                  {{ paths?.cbt_lan?.interface || "Checking…" }}
                </em>
              </li>
              <li>
                <span>Discovery</span>
                <em :class="discovery ? 'ok' : 'bad'">
                  {{ discovery ? "Broadcasting" : "Off" }}
                </em>
              </li>
              <li>
                <span>Run mode</span>
                <em class="ok plain">{{ processMode }}</em>
              </li>
            </ul>
            <div class="home-panel-head home-panel-subhead">
              <h3>Quick actions</h3>
            </div>
            <div class="home-quick">
              <button type="button" :disabled="networkBusy" @click="loadNetwork">
                <Wifi :size="18" aria-hidden="true" />
                <span>{{ networkBusy ? "Scanning…" : "Scan" }}</span>
              </button>
              <button type="button" @click="showIctTools = !showIctTools">
                <Settings :size="18" aria-hidden="true" />
                <span>{{ showIctTools ? "Hide ICT" : "ICT tools" }}</span>
              </button>
              <button type="button" @click="selectNav('overview')">
                <LayoutDashboard :size="18" aria-hidden="true" />
                <span>Overview</span>
              </button>
              <button type="button" @click="openReportsPcs()">
                <Monitor :size="18" aria-hidden="true" />
                <span>PCs</span>
              </button>
            </div>
          </section>
        </div>

        <section class="home-panel network-ict">
          <div class="home-panel-head">
            <h2>For ICT: network & firewall</h2>
            <button type="button" class="btn btn-quiet" @click="showIctTools = !showIctTools">
              {{ showIctTools ? "Hide" : "Show" }}
            </button>
          </div>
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
      <section v-else-if="active === 'exams'" class="exams-dash exams-page">
        <header class="home-hero exams-hero">
          <div class="home-hero-copy">
            <p class="home-greeting">Examinations</p>
            <h1>
              {{ examsHeadline }}
              <CheckCircle2
                v-if="readyExamCount > 0 && masterOnline"
                class="home-hero-check"
                :size="28"
                aria-hidden="true"
              />
            </h1>
            <p class="home-hero-lede">{{ examsSupport }}</p>
            <p v-if="syncNotice" class="inline-ok">{{ syncNotice }}</p>
            <p v-if="cloudIdentityUnconfirmed" class="inline-warn">
              Could not confirm which centre this is — check Cloud login.
            </p>
            <div class="home-hero-actions exams-hero-actions">
              <button
                type="button"
                class="btn btn-primary"
                :disabled="syncBusy || !masterOnline"
                @click="requestDownload"
              >
                <CloudDownload :size="15" aria-hidden="true" />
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
          <div class="home-hero-art" aria-hidden="true">
            <div class="network-hero-stage exams-hero-stage">
              <BookOpen :size="42" stroke-width="1.7" />
              <span
                class="home-hero-stage-check"
                :class="{ off: readyExamCount === 0 }"
              >
                <Check v-if="readyExamCount > 0" :size="16" stroke-width="3" />
                <X v-else :size="14" stroke-width="3" />
              </span>
            </div>
          </div>
        </header>

        <div class="home-metrics exams-metrics">
          <button
            type="button"
            class="home-metric tone-blue"
            :class="{ 'is-active': examsTab === 'downloaded' }"
            :aria-pressed="examsTab === 'downloaded'"
            @click="examsTab = 'downloaded'"
          >
            <span class="home-metric-icon"><BookOpen :size="16" /></span>
            <strong>{{ exams.length || packageCount }}</strong>
            <span>Exams</span>
          </button>
          <button
            type="button"
            class="home-metric tone-violet"
            :class="{ 'is-active': examsTab === 'downloaded' }"
            :aria-pressed="examsTab === 'downloaded'"
            @click="examsTab = 'downloaded'"
          >
            <span class="home-metric-icon"><Users :size="16" /></span>
            <strong>{{ downloadedCandidateTotal }}</strong>
            <span>Candidates</span>
          </button>
          <button
            type="button"
            class="home-metric"
            :class="[
              toSendTotal ? 'tone-orange' : 'tone-sky',
              { 'is-active': examsTab === 'tosend' },
            ]"
            :aria-pressed="examsTab === 'tosend'"
            @click="examsTab = 'tosend'"
          >
            <span class="home-metric-icon"><CloudUpload :size="16" /></span>
            <strong>{{ toSendTotal }}</strong>
            <span>To send</span>
          </button>
          <button
            type="button"
            class="home-metric"
            :class="[
              openIncidentsCount ? 'tone-orange' : 'tone-green',
              { 'is-active': examsTab === 'incidents' },
            ]"
            :aria-pressed="examsTab === 'incidents'"
            @click="examsTab = 'incidents'"
          >
            <span class="home-metric-icon"><TriangleAlert :size="16" /></span>
            <strong>{{ openIncidentsCount }}</strong>
            <span>Incidents</span>
          </button>
        </div>

        <section class="home-panel exams-roster-panel" aria-live="polite">
          <template v-if="examsTab === 'downloaded'">
            <div class="block-head exams-roster-head">
              <div class="exams-roster-title">
                <h2>
                  <template v-if="selectedExam">{{ selectedExam.title || "Examination" }}</template>
                  <template v-else>Candidates</template>
                  <template v-if="exams.length"> ({{ selectedExamCandidateTotal }})</template>
                  <span v-if="liveOnSelectedExam" class="exams-live-count">
                    · {{ liveOnSelectedExam }} live
                  </span>
                </h2>
                <p v-if="selectedExam" class="exams-roster-meta">
                  <template v-if="selectedExam.version">Version {{ selectedExam.version }} · </template>
                  Ready for candidates
                </p>
              </div>
              <div class="exams-roster-tools">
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
                <label v-if="selectedExam" class="exam-search">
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

          <template v-else-if="examsTab === 'tosend'">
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

          <template v-else>
            <div class="block-head exams-roster-head">
              <h2>
                Incidents
                <template v-if="selectedExam">
                  · {{ openIncidentsForExam.length }} open
                </template>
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

            <article v-if="selectedExam" class="exam-row">
              <form class="incident-form" @submit.prevent="logIncident">
                <label>
                  <span>Category</span>
                  <select v-model="incidentForm.category" class="control" required>
                    <option
                      v-for="cat in incidentCategories"
                      :key="cat.value"
                      :value="cat.value"
                    >
                      {{ cat.label }}
                    </option>
                  </select>
                </label>
                <label>
                  <span>Candidate number (optional)</span>
                  <input
                    v-model="incidentForm.candidate_number"
                    type="text"
                    class="control"
                    placeholder="e.g. CBT/2026/001"
                  />
                </label>
                <label class="incident-form-wide">
                  <span>Description</span>
                  <textarea
                    v-model="incidentForm.description"
                    class="control"
                    rows="2"
                    placeholder="What happened?"
                  />
                </label>
                <div class="exam-row-actions">
                  <button type="submit" class="btn btn-primary" :disabled="opsBusy">
                    Log incident
                  </button>
                </div>
              </form>

              <div v-if="incidents.length" class="exam-candidate-list">
                <table class="exam-candidate-table">
                  <thead>
                    <tr>
                      <th>Category</th>
                      <th>Candidate</th>
                      <th>Status</th>
                      <th>When</th>
                      <th class="exam-actions-col">Actions</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr v-for="inc in incidents" :key="String(inc.id)">
                      <td>
                        <div class="exam-candidate-id">
                          <span class="exam-candidate-number">{{
                            incidentCategoryLabel(inc.category)
                          }}</span>
                          <span v-if="inc.description" class="exam-candidate-name">{{
                            inc.description
                          }}</span>
                        </div>
                      </td>
                      <td class="mono">{{ inc.candidate_number || "—" }}</td>
                      <td>
                        <span
                          class="pill"
                          :class="inc.status === 'open' ? 'pill-warn' : 'pill-ok'"
                        >
                          {{ inc.status === "open" ? "Open" : "Resolved" }}
                        </span>
                      </td>
                      <td>{{ inc.created_at || "—" }}</td>
                      <td class="exam-actions-cell">
                        <button
                          v-if="inc.status === 'open'"
                          type="button"
                          class="btn btn-sm"
                          :disabled="opsBusy"
                          @click="resolveIncident(String(inc.id))"
                        >
                          Resolve
                        </button>
                        <span v-else class="muted">—</span>
                      </td>
                    </tr>
                  </tbody>
                </table>
              </div>
              <p v-else class="exam-candidate-empty">
                No incidents logged for this examination yet.
              </p>
            </article>
            <article v-else class="exam-row roster-empty">
              <div class="roster-empty-copy">
                <strong>Select an examination</strong>
                <p>Download an exam first, then log hall incidents against it.</p>
              </div>
            </article>
          </template>
        </section>
      </section>

      <!-- SETTINGS -->
      <section v-else-if="active === 'hardware'" class="settings-dash exams-page">
        <header class="home-hero pcs-hero settings-hero">
          <div class="home-hero-copy">
            <p class="home-greeting">Settings</p>
            <h1>
              {{ settingsHeadline }}
              <CheckCircle2
                v-if="centreLinked && masterOnline"
                class="home-hero-check"
                :size="28"
                aria-hidden="true"
              />
            </h1>
            <p class="home-hero-lede">{{ settingsSupport }}</p>
            <p v-if="settingsNotice" class="inline-ok">{{ settingsNotice }}</p>
            <p v-else-if="opsNotice" class="inline-ok">{{ opsNotice }}</p>
            <div class="home-hero-actions exams-hero-actions">
              <button type="button" class="btn btn-primary" @click="openCentreLink">
                <KeyRound :size="15" aria-hidden="true" />
                {{ centreLinked ? "Change login" : "Configure login" }}
              </button>
              <button
                type="button"
                class="btn"
                :disabled="settingsBusy || opsBusy || refreshing"
                @click="
                  loadCentreSettings();
                  loadOps();
                "
              >
                <RotateCcw
                  :size="15"
                  :class="{ spin: settingsBusy || opsBusy }"
                  aria-hidden="true"
                />
                Refresh
              </button>
            </div>
          </div>
          <div class="home-hero-art" aria-hidden="true">
            <div class="network-hero-stage exams-hero-stage">
              <Settings :size="42" stroke-width="1.7" />
              <span
                class="home-hero-stage-check"
                :class="{ off: !centreLinked || !masterOnline }"
              >
                <Check v-if="centreLinked && masterOnline" :size="16" stroke-width="3" />
                <X v-else :size="14" stroke-width="3" />
              </span>
            </div>
          </div>
        </header>

        <div class="home-metrics exams-metrics settings-metrics">
          <button
            type="button"
            class="home-metric"
            :class="[
              !centreLinked ? 'tone-orange' : masterOnline ? 'tone-green' : 'tone-sky',
              { 'is-active': settingsFocus === 'cloud' },
            ]"
            :aria-pressed="settingsFocus === 'cloud'"
            @click="settingsFocus = 'cloud'"
          >
            <span class="home-metric-icon"><KeyRound :size="16" /></span>
            <strong>{{ settingsCloudLabel }}</strong>
            <span>Cloud</span>
          </button>
          <button
            type="button"
            class="home-metric"
            :class="[
              attendanceCameraEnabled || examFullscreenEnabled
                ? 'tone-green'
                : 'tone-sky',
              { 'is-active': settingsFocus === 'monitoring' },
            ]"
            :aria-pressed="settingsFocus === 'monitoring'"
            @click="settingsFocus = 'monitoring'"
          >
            <span class="home-metric-icon"><Camera :size="16" /></span>
            <strong>{{ settingsMonitoringLabel }}</strong>
            <span>Exam monitoring</span>
          </button>
          <button
            type="button"
            class="home-metric tone-blue"
            :class="{ 'is-active': settingsFocus === 'devices' }"
            :aria-pressed="settingsFocus === 'devices'"
            @click="settingsFocus = 'devices'"
          >
            <span class="home-metric-icon"><HardDrive :size="16" /></span>
            <strong>{{ hardware.length }}</strong>
            <span>Devices</span>
          </button>
        </div>

        <section class="home-panel exams-roster-panel settings-panels" aria-live="polite">
          <article
            v-if="settingsFocus === 'cloud'"
            class="exam-row settings-block"
          >
            <div class="block-head exams-roster-head settings-block-head">
              <div class="exams-roster-title">
                <h2>Cloud login</h2>
                <p class="exams-roster-meta">
                  {{
                    centreLinked
                      ? "Credentials and venue identity for this centre"
                      : "Required before downloading examinations"
                  }}
                </p>
              </div>
              <span
                class="pill"
                :class="
                  !centreLinked
                    ? 'pill-muted'
                    : masterOnline
                      ? 'pill-ok'
                      : 'pill-warn'
                "
              >
                {{
                  !centreLinked
                    ? "Not linked"
                    : masterOnline
                      ? "Cloud online"
                      : "Cloud offline"
                }}
              </span>
            </div>
            <dl v-if="cloudCentre" class="settings-facts">
              <div>
                <dt>College</dt>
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
                <dt>Location</dt>
                <dd>{{ centreLocation }}</dd>
              </div>
              <div v-if="cloudServer">
                <dt>Client number</dt>
                <dd class="mono select-all">{{ cloudServer.client_id || "—" }}</dd>
              </div>
            </dl>
            <p v-else-if="centreLinked && localCentreName" class="settings-fallback">
              Centre: {{ localCentreName }}
            </p>
            <p v-else class="settings-fallback">
              No Cloud identity yet. Configure login to link this venue.
            </p>
            <div class="settings-block-actions">
              <button type="button" class="btn btn-primary" @click="openCentreLink">
                <KeyRound :size="15" aria-hidden="true" />
                {{ centreLinked ? "Change login" : "Configure login" }}
              </button>
              <button
                v-if="centreLinked"
                type="button"
                class="btn"
                :disabled="linkBusy"
                @click="requestClearCredentials"
              >
                {{ linkBusy ? "Removing…" : "Remove login" }}
              </button>
            </div>
          </article>

          <article
            v-if="settingsFocus === 'monitoring'"
            class="exam-row settings-block"
          >
            <div class="block-head exams-roster-head settings-block-head">
              <div class="exams-roster-title">
                <h2>Exam monitoring</h2>
                <p class="exams-roster-meta">
                  Applies the next time a candidate starts a paper
                </p>
              </div>
            </div>
            <label class="setting-toggle">
              <input
                v-model="attendanceCameraEnabled"
                type="checkbox"
                :disabled="settingsBusy"
              />
              <span>
                <strong>Monitor candidates with webcam</strong>
                <em>{{
                  attendanceCameraEnabled
                    ? "On — camera shown on exam page"
                    : "Off — camera hidden on exam page"
                }}</em>
              </span>
            </label>
            <label class="setting-toggle">
              <input
                v-model="examFullscreenEnabled"
                type="checkbox"
                :disabled="settingsBusy"
              />
              <span>
                <strong>Force fullscreen during exam</strong>
                <em>{{
                  examFullscreenEnabled
                    ? "On — candidate app locks to fullscreen"
                    : "Off — candidate stays in a normal window"
                }}</em>
              </span>
            </label>
            <div class="settings-block-actions">
              <button
                type="button"
                class="btn btn-primary"
                :disabled="settingsBusy"
                @click="saveCentreSettings"
              >
                {{ settingsBusy ? "Saving…" : "Save settings" }}
              </button>
              <button
                type="button"
                class="btn"
                :disabled="settingsBusy"
                @click="() => loadCentreSettings()"
              >
                Reload
              </button>
            </div>
          </article>

          <article
            v-if="settingsFocus === 'devices'"
            class="exam-row settings-block"
          >
            <div class="block-head exams-roster-head settings-block-head">
              <div class="exams-roster-title">
                <h2>Devices</h2>
                <p class="exams-roster-meta">
                  Cameras and readers at this centre
                </p>
              </div>
            </div>

            <div class="settings-device-form">
              <p class="settings-device-lede">
                Record hall hardware here. Capture and attendance wiring come later.
              </p>
              <div class="form-grid">
                <label>
                  What kind of device?
                  <select v-model="hwForm.kind" class="control">
                    <option value="webcam">Webcam / camera</option>
                    <option value="fingerprint">Fingerprint reader</option>
                    <option value="smart_card">Smart card reader</option>
                    <option value="qr_scanner">QR / barcode scanner</option>
                  </select>
                </label>
                <label>
                  Manufacturer
                  <input
                    v-model="hwForm.manufacturer"
                    class="control"
                    placeholder="Optional"
                  />
                </label>
                <label>
                  Model
                  <input v-model="hwForm.model" class="control" placeholder="Optional" />
                </label>
                <label>
                  Driver version
                  <input
                    v-model="hwForm.driver_version"
                    class="control"
                    placeholder="Optional"
                  />
                </label>
              </div>
              <div class="settings-block-actions">
                <button
                  type="button"
                  class="btn btn-primary"
                  :disabled="opsBusy"
                  @click="registerHardware"
                >
                  Add device
                </button>
              </div>
            </div>

            <div v-if="hardware.length" class="exam-candidate-list settings-device-list">
              <table class="exam-candidate-table exam-candidate-table-actions">
                <thead>
                  <tr>
                    <th>Device</th>
                    <th>Status</th>
                    <th>Details</th>
                    <th class="exam-actions-col">Actions</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-for="dev in hardware" :key="String(dev.id)">
                    <td>
                      <div class="exam-candidate-id">
                        <span class="exam-candidate-name">{{
                          hardwareKindLabel(dev.kind)
                        }}</span>
                      </div>
                    </td>
                    <td>
                      <span
                        class="pill"
                        :class="dev.status === 'ok' ? 'pill-ok' : 'pill-muted'"
                      >
                        {{ dev.status === "ok" ? "OK" : dev.status || "—" }}
                      </span>
                    </td>
                    <td>
                      {{
                        [dev.manufacturer, dev.model, dev.driver_version]
                          .filter(Boolean)
                          .join(" · ") || "—"
                      }}
                    </td>
                    <td class="exam-actions-cell">
                      <button
                        type="button"
                        class="btn"
                        :disabled="opsBusy"
                        @click="diagnoseHardware(String(dev.id))"
                      >
                        Mark as working
                      </button>
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
            <div v-else class="roster-empty-copy settings-device-empty">
              <strong>No devices listed yet</strong>
              <p>Add a camera or reader if this hall uses them.</p>
            </div>
          </article>
        </section>
      </section>

      <!-- REPORTS -->
      <section v-else-if="active === 'logs'" class="reports-dash exams-page">
        <header class="home-hero pcs-hero reports-hero">
          <div class="home-hero-copy">
            <p class="home-greeting">Reports</p>
            <h1>
              {{ reportsHeadline }}
              <CheckCircle2
                v-if="runtimeOk && candidatesWritingCount === 0 && openIncidentsCount === 0"
                class="home-hero-check"
                :size="28"
                aria-hidden="true"
              />
            </h1>
            <p class="home-hero-lede">{{ reportsSupport }}</p>
            <div class="home-hero-actions exams-hero-actions">
              <button
                type="button"
                class="btn btn-primary"
                title="Copy join address"
                :disabled="!joinAddressSet"
                @click="copyJoinAddress"
              >
                <Copy :size="15" aria-hidden="true" />
                {{ copyNotice || "Copy join address" }}
              </button>
              <button
                type="button"
                class="btn"
                :disabled="reportBusy"
                @click="loadReports()"
              >
                <RotateCcw :size="15" :class="{ spin: reportBusy }" aria-hidden="true" />
                {{ reportBusy ? "Refreshing…" : "Refresh" }}
              </button>
            </div>
          </div>
          <div class="home-hero-art" aria-hidden="true">
            <div class="network-hero-stage exams-hero-stage">
              <BarChart3 :size="42" stroke-width="1.7" />
              <span
                class="home-hero-stage-check"
                :class="{ off: !runtimeOk || openIncidentsCount > 0 }"
              >
                <Check
                  v-if="runtimeOk && openIncidentsCount === 0"
                  :size="16"
                  stroke-width="3"
                />
                <X v-else :size="14" stroke-width="3" />
              </span>
            </div>
          </div>
        </header>

        <div class="home-metrics exams-metrics reports-metrics">
          <button
            type="button"
            class="home-metric tone-blue"
            :class="{ 'is-active': reportsFocus === 'attendance' }"
            :aria-pressed="reportsFocus === 'attendance'"
            @click="reportsFocus = 'attendance'"
          >
            <span class="home-metric-icon"><PenLine :size="16" /></span>
            <strong>{{ reportAttendanceToday }}</strong>
            <span>Attendance today</span>
          </button>
          <button
            type="button"
            class="home-metric"
            :class="[
              openIncidentsCount ? 'tone-orange' : 'tone-green',
              { 'is-active': reportsFocus === 'incidents' },
            ]"
            :aria-pressed="reportsFocus === 'incidents'"
            @click="reportsFocus = 'incidents'"
          >
            <span class="home-metric-icon"><ShieldAlert :size="16" /></span>
            <strong>{{ openIncidentsCount }}</strong>
            <span>Open incidents</span>
          </button>
          <button
            type="button"
            class="home-metric tone-green"
            :class="{ 'is-active': reportsFocus === 'pcs' }"
            :aria-pressed="reportsFocus === 'pcs'"
            @click="reportsFocus = 'pcs'"
          >
            <span class="home-metric-icon"><Monitor :size="16" /></span>
            <strong>{{ onlinePcs }}</strong>
            <span>PCs online</span>
          </button>
          <button
            type="button"
            class="home-metric tone-sky"
            :class="{ 'is-active': reportsFocus === 'sync' }"
            :aria-pressed="reportsFocus === 'sync'"
            @click="reportsFocus = 'sync'"
          >
            <span class="home-metric-icon"><CloudUpload :size="16" /></span>
            <strong>{{ syncHistory.length }}</strong>
            <span>Sync events</span>
          </button>
        </div>

        <section class="home-panel exams-roster-panel reports-panels" aria-live="polite">
          <article
            v-if="reportsFocus === 'attendance'"
            class="exam-row settings-block reports-block"
          >
            <div class="block-head exams-roster-head settings-block-head">
              <div class="exams-roster-title">
                <h2>
                  Attendance
                  <template v-if="reportAttendance.length">
                    ({{ Math.min(reportAttendance.length, 40) }})
                  </template>
                </h2>
                <p class="exams-roster-meta">
                  {{ candidatesWritingCount }} writing now · {{ reportAttendanceToday }} today
                </p>
              </div>
              <button
                type="button"
                class="btn"
                :disabled="!reportAttendance.length"
                @click="exportAttendanceCsv"
              >
                Export CSV
              </button>
            </div>
            <div v-if="reportAttendance.length" class="exam-candidate-list">
              <table class="exam-candidate-table">
                <thead>
                  <tr>
                    <th>Candidate</th>
                    <th>Examination</th>
                    <th>Method</th>
                    <th>Checked in</th>
                  </tr>
                </thead>
                <tbody>
                  <tr
                    v-for="(row, idx) in reportAttendance.slice(0, 40)"
                    :key="String(row.id ?? idx)"
                  >
                    <td>
                      <div class="exam-candidate-id">
                        <span class="exam-candidate-number mono">{{
                          row.candidate_number || "—"
                        }}</span>
                        <span v-if="row.candidate_name" class="exam-candidate-name">{{
                          row.candidate_name
                        }}</span>
                      </div>
                    </td>
                    <td>{{ examTitleFor(row.exam_id) }}</td>
                    <td>
                      <span class="pill pill-muted">{{
                        row.method || row.source || "check-in"
                      }}</span>
                    </td>
                    <td>{{ row.checked_in_at || row.created_at || "—" }}</td>
                  </tr>
                </tbody>
              </table>
            </div>
            <div v-else class="roster-empty-copy">
              <strong>No attendance records yet</strong>
              <p>Check-ins appear here when candidates are recorded for an exam.</p>
            </div>
          </article>

          <article
            v-if="reportsFocus === 'pcs'"
            class="exam-row settings-block reports-block"
          >
            <div class="block-head exams-roster-head settings-block-head">
              <div class="exams-roster-title">
                <h2>
                  Candidate PCs
                  <template v-if="workstations.length">
                    ({{ filteredWorkstations.length }})
                  </template>
                </h2>
                <p class="exams-roster-meta">
                  <template v-if="joinAddressSet">Join {{ studentIp }} · </template>
                  {{ onlinePcs }} online · {{ busyPcs }} signed in
                </p>
              </div>
              <div class="exams-roster-tools">
                <label v-if="exams.length" class="exams-select-label">
                  <span class="sr-only">Exam</span>
                  <select v-model="pcsExamFilter" class="control exams-select">
                    <option value="">All exams</option>
                    <option
                      v-for="exam in exams"
                      :key="String(exam.package_id)"
                      :value="String(exam.package_id)"
                    >
                      {{ exam.title || "Examination" }}
                    </option>
                  </select>
                </label>
                <label class="exam-search">
                  <Search :size="14" aria-hidden="true" />
                  <span class="sr-only">Search candidate PCs</span>
                  <input
                    v-model="pcsSearch"
                    type="search"
                    class="control"
                    placeholder="Search PC, candidate, exam…"
                  />
                </label>
              </div>
            </div>
            <div class="reports-pcs-filters">
              <button
                type="button"
                class="btn btn-sm"
                :class="{ 'is-active-filter': pcsFilter === 'all' }"
                @click="pcsFilter = 'all'"
              >
                All ({{ workstations.length }})
              </button>
              <button
                type="button"
                class="btn btn-sm"
                :class="{ 'is-active-filter': pcsFilter === 'online' }"
                @click="pcsFilter = 'online'"
              >
                Online ({{ onlinePcs }})
              </button>
              <button
                type="button"
                class="btn btn-sm"
                :class="{ 'is-active-filter': pcsFilter === 'busy' }"
                @click="pcsFilter = 'busy'"
              >
                Signed in ({{ busyPcs }})
              </button>
              <button
                type="button"
                class="btn btn-sm"
                :class="{ 'is-active-filter': pcsFilter === 'offline' }"
                @click="pcsFilter = 'offline'"
              >
                Offline ({{ offlinePcs }})
              </button>
            </div>
            <div v-if="filteredWorkstations.length" class="exam-candidate-list">
              <table class="exam-candidate-table exam-candidate-table-pcs">
                <thead>
                  <tr>
                    <th>Computer</th>
                    <th>Status</th>
                    <th>Candidate</th>
                    <th>Examination</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-for="pc in filteredWorkstations" :key="String(pc.id)">
                    <td>
                      <div class="exam-candidate-id">
                        <span class="exam-candidate-number mono">{{
                          pc.ip || pc.device_id || "—"
                        }}</span>
                        <span class="exam-candidate-name">{{
                          pc.display_name || pc.device_id || "Candidate PC"
                        }}</span>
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
                              ? "Signed in"
                              : "Offline"
                        }}
                      </span>
                    </td>
                    <td>
                      <div v-if="pc.current_candidate_number" class="exam-candidate-id">
                        <span class="exam-candidate-number mono">{{
                          pc.current_candidate_number
                        }}</span>
                        <span class="exam-candidate-name">{{
                          pc.current_candidate_name || "—"
                        }}</span>
                      </div>
                      <span v-else class="pcs-idle">—</span>
                    </td>
                    <td>
                      <span v-if="pcLiveExamId(pc)">{{
                        examTitleFor(pcLiveExamId(pc))
                      }}</span>
                      <span v-else class="pcs-idle">—</span>
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
            <div v-else-if="workstations.length && pcsSearch.trim()" class="roster-empty-copy">
              <strong>No PCs match “{{ pcsSearch.trim() }}”</strong>
              <p>Try another computer, candidate, or exam.</p>
            </div>
            <div v-else-if="workstations.length" class="roster-empty-copy">
              <strong>Nothing in this filter</strong>
              <p>Choose All to see every connected computer.</p>
            </div>
            <div v-else class="roster-empty-copy">
              <strong>No candidate PCs yet</strong>
              <p>They appear when Candidate Client connects to this centre.</p>
            </div>
          </article>

          <article
            v-if="reportsFocus === 'incidents'"
            class="exam-row settings-block reports-block"
          >
            <div class="block-head exams-roster-head settings-block-head">
              <div class="exams-roster-title">
                <h2>
                  Incidents
                  <template v-if="reportIncidents.length">
                    ({{ Math.min(reportIncidents.length, 40) }})
                  </template>
                </h2>
                <p class="exams-roster-meta">
                  {{ openIncidentsCount }} open across this centre
                </p>
              </div>
            </div>
            <div v-if="reportIncidents.length" class="exam-candidate-list">
              <table class="exam-candidate-table">
                <thead>
                  <tr>
                    <th>Status</th>
                    <th>Category</th>
                    <th>Examination</th>
                    <th>Detail</th>
                  </tr>
                </thead>
                <tbody>
                  <tr
                    v-for="inc in reportIncidents.slice(0, 40)"
                    :key="String(inc.id)"
                  >
                    <td>
                      <span
                        class="pill"
                        :class="
                          String(inc.status) === 'open' ? 'pill-warn' : 'pill-muted'
                        "
                      >
                        {{ String(inc.status || "—") }}
                      </span>
                    </td>
                    <td>{{ inc.category || "—" }}</td>
                    <td>{{ examTitleFor(inc.exam_id || inc.package_id) }}</td>
                    <td>
                      <div class="exam-candidate-id">
                        <span class="exam-candidate-name">{{
                          inc.description || inc.candidate_number || "—"
                        }}</span>
                        <span v-if="inc.created_at" class="exam-candidate-number mono">{{
                          inc.created_at
                        }}</span>
                      </div>
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
            <div v-else class="roster-empty-copy">
              <strong>No incidents logged</strong>
              <p>Hall incidents logged from Examinations appear here.</p>
            </div>
          </article>

          <article
            v-if="reportsFocus === 'sync'"
            class="exam-row settings-block reports-block"
          >
            <div class="block-head exams-roster-head settings-block-head">
              <div class="exams-roster-title">
                <h2>
                  Sync history
                  <template v-if="syncHistory.length">
                    ({{ Math.min(syncHistory.length, 40) }})
                  </template>
                </h2>
                <p class="exams-roster-meta">Downloads and uploads for this centre</p>
              </div>
              <button
                type="button"
                class="btn"
                :disabled="!syncHistory.length"
                @click="exportSyncHistoryCsv"
              >
                Export CSV
              </button>
            </div>
            <div v-if="syncHistory.length" class="exam-candidate-list">
              <table class="exam-candidate-table">
                <thead>
                  <tr>
                    <th>When</th>
                    <th>Action</th>
                    <th>Result</th>
                    <th>Detail</th>
                  </tr>
                </thead>
                <tbody>
                  <tr
                    v-for="(row, idx) in syncHistory.slice(0, 40)"
                    :key="String(row.id ?? idx)"
                  >
                    <td class="mono">{{ row.at || row.created_at || "—" }}</td>
                    <td>{{ row.action || row.kind || "sync" }}</td>
                    <td>
                      <span
                        class="pill"
                        :class="
                          row.ok === true || row.success === true
                            ? 'pill-ok'
                            : row.ok === false || row.success === false
                              ? 'pill-bad'
                              : 'pill-muted'
                        "
                      >
                        {{
                          row.ok === true || row.success === true
                            ? "OK"
                            : row.ok === false || row.success === false
                              ? "Failed"
                              : row.ok ?? row.success ?? "—"
                        }}
                      </span>
                    </td>
                    <td>{{ row.detail || row.message || "—" }}</td>
                  </tr>
                </tbody>
              </table>
            </div>
            <div v-else class="roster-empty-copy">
              <strong>No sync events yet</strong>
              <p>Download and send activity will show up here.</p>
            </div>
          </article>
        </section>
      </section>

      <!-- BACKUP -->
      <section v-else-if="active === 'backup'" class="settings-dash exams-page">
        <header class="home-hero pcs-hero settings-hero">
          <div class="home-hero-copy">
            <p class="home-greeting">Backup</p>
            <h1>{{ backupHeadline }}</h1>
            <p class="home-hero-lede">{{ backupSupport }}</p>
            <p v-if="backupNotice" class="inline-ok">{{ backupNotice }}</p>
            <div class="home-hero-actions exams-hero-actions">
              <button
                type="button"
                class="btn btn-primary"
                :disabled="
                  backupBusy ||
                  !runtimeOk ||
                  candidatesWritingCount > 0 ||
                  refreshing
                "
                @click="createBackup"
              >
                <Archive :size="15" aria-hidden="true" />
                Create backup
              </button>
              <button
                type="button"
                class="btn"
                :disabled="backupBusy || refreshing"
                @click="() => loadBackup()"
              >
                <RotateCcw
                  :size="15"
                  :class="{ spin: backupBusy }"
                  aria-hidden="true"
                />
                Refresh
              </button>
            </div>
          </div>
          <div class="home-hero-art" aria-hidden="true">
            <div class="network-hero-stage exams-hero-stage">
              <Archive :size="42" stroke-width="1.7" />
              <span
                class="home-hero-stage-check"
                :class="{ off: backups.length === 0 }"
              >
                <Check v-if="backups.length" :size="16" stroke-width="3" />
                <X v-else :size="14" stroke-width="3" />
              </span>
            </div>
          </div>
        </header>

        <div class="home-metrics exams-metrics settings-metrics">
          <div
            class="home-metric"
            :class="backups.length ? 'tone-green' : 'tone-sky'"
          >
            <span class="home-metric-icon"><Archive :size="16" /></span>
            <strong>{{ backups.length }}</strong>
            <span>Saved</span>
          </div>
          <div class="home-metric tone-blue">
            <span class="home-metric-icon"><HardDrive :size="16" /></span>
            <strong>{{
              formatBackupBytes(
                backups.reduce((sum, b) => sum + Number(b.bytes || 0), 0),
              )
            }}</strong>
            <span>On disk</span>
          </div>
          <div class="home-metric tone-orange">
            <span class="home-metric-icon"><ShieldAlert :size="16" /></span>
            <strong>Excluded</strong>
            <span>Exam papers</span>
          </div>
        </div>

        <section class="home-panel exams-roster-panel reports-panels" aria-live="polite">
          <article class="exam-row settings-block reports-block">
            <div class="block-head exams-roster-head settings-block-head">
              <div class="exams-roster-title">
                <h2>
                  Local backups
                  <template v-if="backups.length">({{ backups.length }})</template>
                </h2>
                <p class="exams-roster-meta mono">
                  {{ String(backupStatus?.backup_dir || "./data/backups") }}
                </p>
              </div>
            </div>
            <div v-if="backupRows.length" class="exam-candidate-list">
              <table
                class="exam-candidate-table exam-candidate-table-actions exam-candidate-table-backups"
              >
                <thead>
                  <tr>
                    <th>Created</th>
                    <th>Size</th>
                    <th>Tables</th>
                    <th>Notes</th>
                    <th class="exam-actions-col">Actions</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-for="row in backupRows" :key="row.id">
                    <td>
                      <div class="exam-candidate-id">
                        <span class="exam-candidate-number">{{
                          row.whenPrimary
                        }}</span>
                        <span
                          v-if="row.whenSecondary"
                          class="exam-candidate-name mono"
                        >{{ row.whenSecondary }}</span>
                      </div>
                    </td>
                    <td>
                      <span class="backup-size">{{
                        formatBackupBytes(row.bytes)
                      }}</span>
                    </td>
                    <td>
                      <span class="pill pill-muted">{{
                        row.tables ?? "—"
                      }}</span>
                    </td>
                    <td>
                      <p class="backup-notes" :title="String(row.notes || '')">
                        {{ row.notes || "Operational backup" }}
                      </p>
                    </td>
                    <td class="exam-actions-cell">
                      <div class="exam-row-actions backup-row-actions">
                        <button
                          type="button"
                          class="btn btn-sm"
                          :disabled="
                            backupBusy ||
                            !runtimeOk ||
                            candidatesWritingCount > 0
                          "
                          @click="askRestoreBackup(row.id)"
                        >
                          Restore
                        </button>
                        <button
                          type="button"
                          class="btn btn-sm btn-ghost-danger"
                          :disabled="backupBusy"
                          @click="askDeleteBackup(row.id)"
                        >
                          Delete
                        </button>
                      </div>
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
            <div v-else class="roster-empty-copy">
              <strong>No backups yet</strong>
              <p>
                Create one before a sitting. Papers stay out of the archive —
                download exams again after any restore.
              </p>
            </div>
          </article>
        </section>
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

    <LinkCentrePanel
      v-if="showLinkPanel"
      :title="linkPanelTitle"
      :subtitle="linkPanelSubtitle"
      :form="linkForm"
      :busy="linkBusy"
      :notice="linkNotice"
      can-cancel
      @save="saveCredentials"
      @cancel="dismissLinkPanel"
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

    <ConfirmDialog
      v-if="showBackupRestoreConfirm"
      title="Restore this backup?"
      message="This overwrites local operational data (sessions, attendance, incidents, sync metadata). Examination question packages are not restored — download exams from Cloud afterwards. Blocked while candidates are writing."
      confirm-label="Restore backup"
      danger
      :busy="backupBusy"
      @confirm="confirmRestoreBackup"
      @cancel="
        showBackupRestoreConfirm = false;
        backupTargetId = '';
      "
    />

    <ConfirmDialog
      v-if="showBackupDeleteConfirm"
      title="Delete this backup?"
      message="The backup folder will be removed from this computer. This cannot be undone."
      confirm-label="Delete backup"
      danger
      :busy="backupBusy"
      @confirm="confirmDeleteBackup"
      @cancel="
        showBackupDeleteConfirm = false;
        backupTargetId = '';
      "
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
.incident-form {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.75rem 1rem;
  padding: 1rem 1.1rem 0.25rem;
}
.incident-form label {
  display: grid;
  gap: 0.35rem;
}
.incident-form label span {
  font-size: 0.8rem;
  color: var(--muted);
}
.incident-form-wide {
  grid-column: 1 / -1;
}
.incident-form .exam-row-actions {
  grid-column: 1 / -1;
  justify-content: flex-start;
  padding-bottom: 0.75rem;
}
.muted {
  color: var(--muted);
}
.setting-toggle {
  display: flex;
  align-items: flex-start;
  gap: 0.75rem;
  margin: 0.55rem 0 0;
  padding: 0.85rem 0.95rem;
  border: 1px solid color-mix(in srgb, var(--line) 88%, transparent);
  border-radius: var(--radius);
  background: color-mix(in srgb, var(--panel) 70%, transparent);
  cursor: pointer;
  transition: border-color 160ms ease, background 160ms ease;
}
.setting-toggle:hover {
  border-color: color-mix(in srgb, var(--azure-600) 28%, var(--line));
  background: color-mix(in srgb, var(--azure-50) 45%, transparent);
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
