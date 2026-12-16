<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, reactive, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import UpdateGate from './components/UpdateGate.vue'

type Step = 'login' | 'exams' | 'instructions' | 'exam' | 'done'

const step = ref<Step>('login')
const busy = ref(false)
const error = ref('')
const notice = ref('')
const showCentreSetup = ref(false)
const showPassword = ref(false)
const currentIndex = ref(0)
const remainingSeconds = ref(0)
const timerExpired = ref(false)
const centreOnline = ref(true)
const centreCheckBusy = ref(false)
const showSubmitConfirm = ref(false)
type AlertKind = 'error' | 'ok' | 'busy'
const showAlert = ref(false)
const alertKind = ref<AlertKind>('error')
const alertTitle = ref('')
const alertMessage = ref('')

/** Phase 15-lite attendance camera (device webcam). */
type CamStatus = 'idle' | 'starting' | 'live' | 'capturing' | 'unavailable'
const ATTENDANCE_CAPTURE_TARGET = 5
const camStatus = ref<CamStatus>('idle')
const camHint = ref('')
const camCaptureCount = ref(0)
const camVideoRef = ref<HTMLVideoElement | null>(null)
const attendanceCameraEnabled = ref(true)
const examFullscreenEnabled = ref(true)
/** True only if this session entered fullscreen/kiosk chrome. */
const examChromeActive = ref(false)
let camStream: MediaStream | null = null
let camCaptureTimers: number[] = []

const config = reactive({
  runtime_base_url: 'http://127.0.0.1:9080',
  display_name: '',
  device_id: '',
  centre_name: '' as string | null,
  registered: false,
})

const loginForm = reactive({ candidate_number: '', password: '' })
const session = reactive({
  candidate_number: '',
  candidate_name: '',
  profile: null as any | null,
  exams: [] as any[],
  selected: null as any | null,
  paper: null as any | null,
  answers: {} as Record<string, string>,
  markedForReview: {} as Record<string, boolean>,
  extra_minutes: 0,
  session_started_at: null as string | null,
})

const saveStatus = ref<'idle' | 'saving' | 'saved' | 'pending' | 'error'>('idle')
const reviewCount = computed(
  () => Object.values(session.markedForReview).filter(Boolean).length,
)

const questions = computed(() => {
  const paper = session.paper?.paper || session.paper || {}
  const items = Array.isArray(paper.items) ? paper.items : []
  const fromSections = Array.isArray(paper.sections)
    ? paper.sections.flatMap((s: any) => s.items || [])
    : []
  return [...items, ...fromSections]
})

const currentQuestion = computed(() => questions.value[currentIndex.value] || null)

const answeredCount = computed(() =>
  questions.value.filter((q, idx) => {
    const key = itemKey(q, idx)
    return String(session.answers[key] || '').trim().length > 0
  }).length,
)

function isMarkedForReview(idx: number) {
  const q = questions.value[idx]
  if (!q) return false
  return !!session.markedForReview[itemKey(q, idx)]
}

function questionSectionLabel(item: any) {
  return (
    item?.from_pool_title ||
    item?.section_title ||
    item?.section?.title ||
    ''
  )
}

const currentSectionLabel = computed(() =>
  currentQuestion.value ? questionSectionLabel(currentQuestion.value) : '',
)

const defaultInstructionSteps = [
  {
    icon: 'book',
    html: 'Read every question carefully before answering.',
  },
  {
    icon: 'swap',
    html: 'Move between questions with the sidebar, <strong>Previous/Next</strong>, or arrow keys.',
  },
  {
    icon: 'cloud',
    html: 'Answers are saved automatically while you work.',
  },
  {
    icon: 'ban',
    html: 'Do not leave your seat or use unauthorized materials.',
  },
  {
    icon: 'send',
    html: 'When finished, click <strong>Submit Exam</strong>. You cannot continue after submission.',
  },
] as const

const instructionGuide = computed(() => {
  const duration = allottedMinutes.value || durationMinutes.value
  const timerCopy = duration
    ? `You have <strong>${duration} minutes</strong>. The timer starts when you begin and cannot be paused by you. If time runs out, answers are submitted automatically.`
    : 'A countdown timer will appear at the top of the exam screen once you start.'
  return [
    {
      key: 'timer',
      title: 'Timer',
      html: timerCopy,
    },
    {
      key: 'keys',
      title: 'Keyboard shortcuts',
      html: '<strong>← →</strong> or <strong>↑ ↓</strong> move between questions. Press <strong>A–D</strong> (or the option letter) to select an answer.',
    },
    {
      key: 'submit',
      title: 'Submission',
      html: 'Use <strong>Submit Exam</strong> at the top of the exam screen when you are done. Confirm carefully — you cannot return after submitting. Unanswered questions remain open until then.',
    },
  ]
})

const instructionsHtml = computed(() => {
  const paper = session.paper?.paper || session.paper || {}
  const raw =
    paper.instructions ||
    paper.examination?.instructions ||
    ''
  if (raw && String(raw).trim()) return String(raw)
  return `<ol>${defaultInstructionSteps.map((s) => `<li>${s.html}</li>`).join('')}</ol>`
})

const instructionSteps = computed(() => {
  const html = instructionsHtml.value
  const items = [...html.matchAll(/<li[^>]*>([\s\S]*?)<\/li>/gi)].map((m) =>
    String(m[1] || '').trim(),
  )
  if (!items.length) {
    return defaultInstructionSteps.map((s) => ({ icon: s.icon, html: s.html }))
  }
  return items.map((item, idx) => ({
    icon: defaultInstructionSteps[idx % defaultInstructionSteps.length].icon,
    html: item,
  }))
})

const examTitle = computed(
  () => session.selected?.title || session.paper?.exam?.title || 'Examination',
)

/** Prefer the mock wrap: “…Education” then “Exam Venue” on its own line. */
const loginCentreLines = computed(() => {
  const raw = String(config.centre_name || 'CBT Examination').trim()
  const match = raw.match(/^(.*?)(?:\s+(Exam\s+Venue))$/i)
  if (match) return [match[1].trim(), match[2].trim()]
  return [raw]
})

const durationMinutes = computed(() => {
  const paper = session.paper?.paper || session.paper || {}
  const exam = session.paper?.exam
  const schedule = exam?.schedule || {}
  const raw =
    paper.duration_minutes ??
    paper.examination?.duration_minutes ??
    schedule.duration_minutes ??
    session.selected?.duration_minutes ??
    null
  const n = Number(raw)
  return Number.isFinite(n) && n > 0 ? n : null
})

const allottedMinutes = computed(() => {
  const base = durationMinutes.value || 0
  const extra = Number(session.extra_minutes) || 0
  return Math.max(0, base + extra)
})

const timerDisplay = computed(() => formatDuration(remainingSeconds.value))

const timerTotalSeconds = computed(() => Math.max(0, allottedMinutes.value * 60))

/** Fraction of allotted time still remaining (0–1). */
const timerRemainingRatio = computed(() => {
  const total = timerTotalSeconds.value
  if (!total) return 1
  return Math.max(0, Math.min(1, remainingSeconds.value / total))
})

/** Red from 10% remaining; blink + “almost up” from 5%. */
const timerTone = computed(() => {
  if (timerExpired.value || remainingSeconds.value <= 0) return 'critical'
  if (timerRemainingRatio.value <= 0.1) return 'critical'
  return 'ok'
})

const timerAlmostUp = computed(
  () =>
    !timerExpired.value &&
    remainingSeconds.value > 0 &&
    timerRemainingRatio.value <= 0.05,
)

const totalMarks = computed(() => {
  const paper = session.paper?.paper || session.paper || {}
  return paper.total_marks ?? paper.examination?.total_marks ?? null
})

const marksLabel = computed(() => {
  if (totalMarks.value == null) return null
  const n = Number(totalMarks.value)
  if (!Number.isFinite(n)) return `${totalMarks.value} marks`
  return `${n.toFixed(2)} marks`
})

const initials = computed(() => {
  const p = session.profile || {}
  const first = (p.first_name || session.candidate_name || '?').trim()
  const last = (p.last_name || '').trim()
  const a = first.charAt(0) || '?'
  const b = last.charAt(0) || (session.candidate_name.split(/\s+/)[1] || '').charAt(0) || ''
  return (a + b).toUpperCase()
})

const photoUrl = computed(() => session.profile?.photo_url || null)

const answerProgress = computed(() => {
  const total = questions.value.length
  if (!total) return 0
  return Math.round((answeredCount.value / total) * 100)
})

const timeProgress = computed(() => Math.round(timerRemainingRatio.value * 100))

const currentOptions = computed(() =>
  currentQuestion.value ? optionsOf(currentQuestion.value) : [],
)

const binaryOptions = computed(() => currentOptions.value.length > 0 && currentOptions.value.length <= 2)

const questionTypeLabel = computed(() => {
  const q = currentQuestion.value as any
  if (!q) return ''
  const raw = q.question?.type || q.type || q.question_type || q.item_type || ''
  const normalized = String(raw).toLowerCase().replace(/[_-]+/g, ' ').trim()
  if (normalized) {
    return normalized.replace(/\b\w/g, (c) => c.toUpperCase())
  }
  if (!currentOptions.value.length) return 'Written Response'
  if (binaryOptions.value) return 'True / False'
  return 'Single Choice'
})

const examFrozen = computed(() => step.value === 'exam' && !centreOnline.value)

let heartbeatTimer: number | undefined
let connectivityTimer: number | undefined
let autosaveTimer: number | undefined
let autosaveSoonTimer: number | undefined
let countdownTimer: number | undefined
let examEndsAtMs = 0
let timeoutSubmitStarted = false
let connectivityFailStreak = 0
let countdownPausedForFreeze = false

function formatDuration(totalSec: number) {
  const s = Math.max(0, Math.floor(totalSec))
  const h = Math.floor(s / 3600)
  const m = Math.floor((s % 3600) / 60)
  const sec = s % 60
  const mm = String(m).padStart(2, '0')
  const ss = String(sec).padStart(2, '0')
  if (h > 0) return `${h}:${mm}:${ss}`
  return `${mm}:${ss}`
}

function stopCountdown() {
  if (countdownTimer) window.clearInterval(countdownTimer)
  countdownTimer = undefined
}

function tickCountdown() {
  const left = Math.max(0, Math.ceil((examEndsAtMs - Date.now()) / 1000))
  remainingSeconds.value = left
  if (left <= 0) {
    timerExpired.value = true
    stopCountdown()
    void autoSubmitOnTimeout()
  }
}

function startCountdown() {
  stopCountdown()
  timerExpired.value = false
  timeoutSubmitStarted = false
  countdownPausedForFreeze = false
  const minutes = allottedMinutes.value
  if (!minutes) {
    remainingSeconds.value = 0
    return
  }
  examEndsAtMs = Date.now() + minutes * 60 * 1000
  remainingSeconds.value = minutes * 60
  countdownTimer = window.setInterval(tickCountdown, 250)
}

function pauseCountdownForFreeze() {
  if (countdownPausedForFreeze || timerExpired.value) return
  tickCountdown()
  stopCountdown()
  countdownPausedForFreeze = true
}

function resumeCountdownAfterFreeze() {
  if (!countdownPausedForFreeze || timerExpired.value) return
  if (remainingSeconds.value <= 0) {
    countdownPausedForFreeze = false
    timerExpired.value = true
    void autoSubmitOnTimeout()
    return
  }
  examEndsAtMs = Date.now() + remainingSeconds.value * 1000
  countdownPausedForFreeze = false
  stopCountdown()
  countdownTimer = window.setInterval(tickCountdown, 250)
}

async function leaveExamChrome() {
  if (!examChromeActive.value) return
  try {
    await invoke('exit_exam_mode')
  } catch {
    /* ignore */
  }
  // Let AppKit finish any native fullscreen transition before restoring chrome.
  await new Promise((r) => window.setTimeout(r, 700))
  try {
    await invoke('restore_window_chrome')
  } catch {
    /* ignore */
  }
  examChromeActive.value = false
}

function clearScheduledAutosave() {
  if (autosaveSoonTimer) {
    window.clearTimeout(autosaveSoonTimer)
    autosaveSoonTimer = undefined
  }
}

/** Wait until the tap has painted, then save. Rapid Next/Previous stays on one request. */
function scheduleAutosave() {
  clearScheduledAutosave()
  autosaveSoonTimer = window.setTimeout(() => {
    autosaveSoonTimer = undefined
    void autosave()
  }, 350)
}

async function finishExamAndLogout(message: string) {
  clearScheduledAutosave()
  if (autosaveTimer) {
    window.clearInterval(autosaveTimer)
    autosaveTimer = undefined
  }
  stopCountdown()
  stopAttendanceCamera()
  await leaveExamChrome()
  resetToLogin()
  presentAlert('ok', 'Session complete', message)
}

function clearAttendanceCaptureTimers() {
  for (const id of camCaptureTimers) window.clearTimeout(id)
  camCaptureTimers = []
}

function stopAttendanceCamera() {
  clearAttendanceCaptureTimers()
  if (camStream) {
    for (const track of camStream.getTracks()) track.stop()
    camStream = null
  }
  const video = camVideoRef.value
  if (video) {
    video.srcObject = null
  }
  camCaptureCount.value = 0
  if (camStatus.value !== 'unavailable') camStatus.value = 'idle'
}

function applyCentreConfig(config: any) {
  if (!config || typeof config !== 'object') return
  if ('attendance_camera_enabled' in config) {
    attendanceCameraEnabled.value = config.attendance_camera_enabled === true
    if (!attendanceCameraEnabled.value) {
      stopAttendanceCamera()
      camHint.value = ''
    }
  }
  if ('exam_fullscreen_enabled' in config) {
    examFullscreenEnabled.value = config.exam_fullscreen_enabled === true
  } else if (config.exam_fullscreen_enabled == null) {
    examFullscreenEnabled.value = true
  }
}

function scheduleAttendanceCaptures() {
  clearAttendanceCaptureTimers()
  const remaining = ATTENDANCE_CAPTURE_TARGET - camCaptureCount.value
  if (remaining <= 0) return
  const durationSec = Math.max(60, (allottedMinutes.value || 60) * 60)
  // Space remaining captures evenly across the paper, keeping the last one before time-up.
  const intervalMs = Math.max(
    15_000,
    Math.floor((durationSec * 1000) / ATTENDANCE_CAPTURE_TARGET),
  )
  for (let i = 0; i < remaining; i += 1) {
    const delay = intervalMs * (i + 1)
    if (delay >= durationSec * 1000 - 5_000) break
    const timer = window.setTimeout(() => {
      void uploadAttendanceStill('interval')
    }, delay)
    camCaptureTimers.push(timer)
  }
}

async function uploadAttendanceStill(kind: 'start' | 'interval' = 'interval') {
  if (!session.selected || !attendanceCameraEnabled.value) return
  if (camStatus.value !== 'live' && camStatus.value !== 'capturing') return
  if (camCaptureCount.value >= ATTENDANCE_CAPTURE_TARGET && kind !== 'start') return

  const prev = camStatus.value
  camStatus.value = 'capturing'
  const photo = await captureAttendanceStill()
  camStatus.value = prev === 'capturing' ? 'live' : prev

  const statusForCentre = photo ? 'captured' : 'unavailable'
  try {
    await invoke('record_attendance', {
      packageId: session.selected.package_id,
      candidateNumber: session.candidate_number,
      candidateName:
        session.profile?.candidate_name || session.candidate_name || null,
      cameraStatus: statusForCentre,
      photoBase64: photo,
      photoContentType: photo ? 'image/jpeg' : null,
    })
    if (photo) {
      camCaptureCount.value += 1
      camHint.value =
        camCaptureCount.value >= ATTENDANCE_CAPTURE_TARGET
          ? `Monitoring on — ${camCaptureCount.value} photos captured.`
          : `Monitoring on — ${camCaptureCount.value}/${ATTENDANCE_CAPTURE_TARGET} photos.`
    }
  } catch (e) {
    console.warn('attendance capture', e)
    if (!camHint.value) {
      camHint.value = 'Live camera on — attendance sync pending.'
    }
  }
}

async function waitForVideoFrame(video: HTMLVideoElement, timeoutMs = 2500) {
  if (video.videoWidth > 0 && video.videoHeight > 0) return
  await new Promise<void>((resolve) => {
    const done = () => {
      video.removeEventListener('loadeddata', done)
      window.clearTimeout(timer)
      resolve()
    }
    const timer = window.setTimeout(done, timeoutMs)
    video.addEventListener('loadeddata', done, { once: true })
  })
}

async function captureAttendanceStill(): Promise<string | null> {
  const video = camVideoRef.value
  if (!video || video.videoWidth < 2 || video.videoHeight < 2) return null
  const maxW = 640
  const scale = Math.min(1, maxW / video.videoWidth)
  const w = Math.max(1, Math.round(video.videoWidth * scale))
  const h = Math.max(1, Math.round(video.videoHeight * scale))
  const canvas = document.createElement('canvas')
  canvas.width = w
  canvas.height = h
  const ctx = canvas.getContext('2d')
  if (!ctx) return null
  // Mirror to match the preview orientation.
  ctx.translate(w, 0)
  ctx.scale(-1, 1)
  ctx.drawImage(video, 0, 0, w, h)
  return canvas.toDataURL('image/jpeg', 0.72)
}

async function startAttendanceCameraAndCheckIn() {
  if (!session.selected || !attendanceCameraEnabled.value) return
  camStatus.value = 'starting'
  camHint.value = ''
  camCaptureCount.value = 0
  clearAttendanceCaptureTimers()
  if (camStream) {
    for (const track of camStream.getTracks()) track.stop()
    camStream = null
  }

  try {
    if (!navigator.mediaDevices?.getUserMedia) {
      throw new Error('Camera API not available on this workstation')
    }
    camStream = await navigator.mediaDevices.getUserMedia({
      audio: false,
      video: {
        facingMode: 'user',
        width: { ideal: 640 },
        height: { ideal: 480 },
      },
    })
    // Ensure the exam step has mounted the <video> before attaching.
    await nextTick()
    const video = camVideoRef.value
    if (video) {
      video.srcObject = camStream
      video.muted = true
      await video.play().catch(() => undefined)
      await waitForVideoFrame(video)
    }
    camStatus.value = 'live'
    camHint.value = 'Monitoring on — capturing attendance photos…'
    await uploadAttendanceStill('start')
    scheduleAttendanceCaptures()
  } catch (e) {
    stopAttendanceCamera()
    camStatus.value = 'unavailable'
    camHint.value = 'Camera unavailable — exam continues. Invigilator can verify manually.'
    console.warn('attendance camera', e)
    try {
      await invoke('record_attendance', {
        packageId: session.selected.package_id,
        candidateNumber: session.candidate_number,
        candidateName:
          session.profile?.candidate_name || session.candidate_name || null,
        cameraStatus: 'unavailable',
        photoBase64: null,
        photoContentType: null,
      })
    } catch (err) {
      console.warn('attendance check-in', err)
    }
  }
}

async function autoSubmitOnTimeout() {
  if (timeoutSubmitStarted) return
  if (step.value !== 'exam' || !session.selected) return
  timeoutSubmitStarted = true
  busy.value = true
  presentAlert('busy', 'Time is up', 'Submitting your answers…')
  try {
    if (autosaveTimer) window.clearInterval(autosaveTimer)
    await invoke('submit_exam', {
      packageId: session.selected.package_id,
      candidateNumber: session.candidate_number,
      answers: JSON.parse(JSON.stringify(session.answers || {})),
      markedForReview: markedForReviewList(),
    })
    await finishExamAndLogout('Time expired — your answers were submitted. Sign in for the next candidate.')
  } catch (e) {
    presentAlert(
      'error',
      'Submission failed',
      `${String(e)}\n\nTime expired, but submission failed. Try Submit exam again.`,
    )
    timeoutSubmitStarted = false
  } finally {
    busy.value = false
  }
}

onMounted(async () => {
  window.addEventListener('keydown', onExamKeydown)
  try {
    const cfg = await invoke<any>('get_config')
    Object.assign(config, {
      runtime_base_url: cfg.runtime_base_url,
      display_name: cfg.display_name || '',
      device_id: cfg.device_id || '',
      centre_name: cfg.centre_name,
      registered: !!cfg.registered,
    })
    void bootstrapCentre()
  } catch (e) {
    presentAlert('error', 'Startup failed', e)
  }
})

onUnmounted(() => {
  window.removeEventListener('keydown', onExamKeydown)
  stopHeartbeat()
  stopConnectivityMonitor()
  stopCountdown()
  stopAttendanceCamera()
  if (autosaveTimer) window.clearInterval(autosaveTimer)
  if (autosaveSoonTimer) window.clearTimeout(autosaveSoonTimer)
})

async function bootstrapCentre() {
  try {
    const payload = await invoke<any>('ensure_centre', {
      baseUrl: config.runtime_base_url || null,
    })
    if (payload?.config) {
      Object.assign(config, {
        runtime_base_url: payload.config.runtime_base_url,
        display_name: payload.config.display_name || config.display_name,
        device_id: payload.config.device_id || config.device_id,
        centre_name: payload.config.centre_name,
        registered: true,
      })
    }
    if (payload?.centre?.centre_name) config.centre_name = payload.centre.centre_name
    centreOnline.value = true
    connectivityFailStreak = 0
    startHeartbeat()
    startConnectivityMonitor()
  } catch {
    centreOnline.value = false
    presentAlert(
      'ok',
      'Centre not found yet',
      'You can still try login after the Runtime is online, or set the URL under Centre setup.',
    )
    startConnectivityMonitor()
  }
}

function startHeartbeat() {
  stopHeartbeat()
  heartbeatTimer = window.setInterval(async () => {
    try {
      await invoke('heartbeat')
    } catch {
      /* offline-tolerant */
    }
  }, 20000)
}

function stopHeartbeat() {
  if (heartbeatTimer) window.clearInterval(heartbeatTimer)
  heartbeatTimer = undefined
}

function connectivityIntervalMs() {
  return step.value === 'exam' ? 4000 : 12000
}

function startConnectivityMonitor() {
  stopConnectivityMonitor()
  void checkCentreReachability()
  connectivityTimer = window.setInterval(() => {
    void checkCentreReachability()
  }, connectivityIntervalMs())
}

function refreshConnectivityMonitor() {
  startConnectivityMonitor()
}

function stopConnectivityMonitor() {
  if (connectivityTimer) window.clearInterval(connectivityTimer)
  connectivityTimer = undefined
}

async function checkCentreReachability() {
  if (centreCheckBusy.value) return
  centreCheckBusy.value = true
  try {
    await invoke('ping_runtime')
    connectivityFailStreak = 0
    const wasOffline = !centreOnline.value
    centreOnline.value = true
    if (wasOffline && step.value === 'exam') {
      resumeCountdownAfterFreeze()
      presentAlert('ok', 'Centre restored', 'Centre server restored. Exam resumed.')
    }
  } catch {
    connectivityFailStreak += 1
    // Require two failed pings during exam to avoid brief blips freezing candidates.
    const threshold = step.value === 'exam' ? 2 : 1
    if (connectivityFailStreak >= threshold) {
      const wasOnline = centreOnline.value
      centreOnline.value = false
      if (wasOnline && step.value === 'exam') {
        pauseCountdownForFreeze()
        showSubmitConfirm.value = false
        clearAlert()
      }
    }
  } finally {
    centreCheckBusy.value = false
  }
}

async function saveCentreUrl() {
  busy.value = true
  error.value = ''
  try {
    const payload = await invoke<any>('ensure_centre', {
      baseUrl: config.runtime_base_url,
    })
    if (payload?.config) {
      config.centre_name = payload.config.centre_name
      config.registered = true
    }
    showCentreSetup.value = false
    centreOnline.value = true
    connectivityFailStreak = 0
    startHeartbeat()
    refreshConnectivityMonitor()
    presentAlert('ok', 'Connected', `Connected to ${config.centre_name || 'centre'}.`)
  } catch (e) {
    centreOnline.value = false
    presentAlert('error', 'Connection failed', e)
  } finally {
    busy.value = false
  }
}

function clearAlert() {
  showAlert.value = false
  alertTitle.value = ''
  alertMessage.value = ''
  alertKind.value = 'error'
}

function dismissAlert() {
  if (alertKind.value === 'busy') return
  clearAlert()
}

function presentAlert(kind: AlertKind, title: string, message: unknown) {
  const text =
    String(message || '').trim() ||
    (kind === 'ok' ? 'Done.' : kind === 'busy' ? 'Please wait…' : 'Something went wrong. Please try again.')
  alertKind.value = kind
  alertTitle.value = title
  alertMessage.value = text
  showAlert.value = true
  error.value = ''
  notice.value = ''
}

function presentLoginError(message: unknown) {
  presentAlert('error', 'Sign-in failed', message)
}

async function doLogin() {
  busy.value = true
  error.value = ''
  notice.value = ''
  clearAlert()
  try {
    try {
      await invoke('ensure_centre', { baseUrl: config.runtime_base_url || null })
    } catch {
      /* login surfaces clearer error */
    }
    const payload = await invoke<any>('candidate_login', {
      candidateNumber: loginForm.candidate_number.trim(),
      password: loginForm.password,
    })
    const data = payload.data || payload
    session.candidate_number = data.candidate_number
    session.candidate_name = data.candidate_name
    session.profile = data.profile || {
      candidate_number: data.candidate_number,
      candidate_name: data.candidate_name,
    }
    session.exams = data.exams || []
    if (data.centre_name) config.centre_name = data.centre_name
    applyCentreConfig(data.centre_config)
    startHeartbeat()

    const startable = session.exams.filter((exam: any) => examCanStart(exam))
    if (session.exams.length === 1 && startable.length === 1) {
      await openExam(session.exams[0])
    } else {
      step.value = 'exams'
      notice.value = ''
    }
  } catch (e) {
    presentLoginError(e)
  } finally {
    busy.value = false
  }
}

async function openExam(exam: any) {
  if (!examCanStart(exam)) {
    presentAlert(
      'error',
      'Cannot start exam',
      examAttemptsExhausted(exam)
        ? 'This examination allows only one attempt and it is already complete.'
        : 'You cannot start this examination right now.',
    )
    step.value = 'exams'
    return
  }
  busy.value = true
  clearAlert()
  try {
    session.selected = exam
    const payload = await invoke<any>('start_exam', {
      packageId: exam.package_id,
      candidateNumber: session.candidate_number,
    })
    const data = payload.data || payload
    session.paper = data.paper
    session.extra_minutes = Number(data.candidate?.extra_minutes || data.session?.extra_minutes || 0) || 0
    session.session_started_at = data.session?.started_at || null
    if (data.candidate) {
      session.profile = {
        ...(session.profile || {}),
        ...data.candidate,
        candidate_name: data.candidate.candidate_name || session.candidate_name,
      }
    }
    session.answers = {}
    session.markedForReview = {}
    const saved = data.saved_answers?.answers
    if (saved && typeof saved === 'object') session.answers = { ...saved }
    const flagged = data.saved_answers?.marked_for_review
    if (Array.isArray(flagged)) {
      for (const key of flagged) {
        if (key != null && String(key).trim()) session.markedForReview[String(key)] = true
      }
    }
    applyCentreConfig(data.centre_config)
    currentIndex.value = 0
    saveStatus.value = 'idle'
    step.value = 'instructions'
  } catch (e) {
    presentAlert('error', 'Could not open exam', e)
  } finally {
    busy.value = false
  }
}

async function beginExam() {
  clearAlert()
  if (!allottedMinutes.value) {
    presentAlert(
      'error',
      'Exam not ready',
      'This paper has no duration set. Ask the invigilator before starting.',
    )
    return
  }
  await checkCentreReachability()
  if (!centreOnline.value) {
    presentAlert(
      'error',
      'Centre unreachable',
      'Centre server is unreachable. Wait for reconnection before starting the exam.',
    )
    return
  }
  examChromeActive.value = false
  if (examFullscreenEnabled.value) {
    try {
      await invoke('enter_exam_mode')
      examChromeActive.value = true
    } catch {
      /* browser/dev */
    }
  }
  currentIndex.value = 0
  step.value = 'exam'
  startCountdown()
  refreshConnectivityMonitor()
  void checkCentreReachability()
  if (autosaveTimer) window.clearInterval(autosaveTimer)
  autosaveTimer = window.setInterval(() => {
    void autosave()
  }, 15000)
  // Soft-fail webcam attendance — never blocks starting the paper.
  if (attendanceCameraEnabled.value) {
    void startAttendanceCameraAndCheckIn()
  } else {
    stopAttendanceCamera()
    camStatus.value = 'idle'
    camHint.value = ''
  }
}

function markedForReviewList() {
  return Object.entries(session.markedForReview)
    .filter(([, on]) => on)
    .map(([key]) => key)
}

function toggleMarkForReview() {
  if (!currentQuestion.value || examFrozen.value) return
  const key = itemKey(currentQuestion.value, currentIndex.value)
  session.markedForReview[key] = !session.markedForReview[key]
  scheduleAutosave()
}

async function autosave() {
  if (step.value !== 'exam' || !session.selected || examFrozen.value) return
  saveStatus.value = 'saving'
  try {
    await invoke('save_answers', {
      packageId: session.selected.package_id,
      candidateNumber: session.candidate_number,
      answers: session.answers,
      markedForReview: markedForReviewList(),
    })
    saveStatus.value = 'saved'
  } catch {
    saveStatus.value = 'pending'
  }
}

function cancelSubmitConfirm() {
  if (busy.value) return
  showSubmitConfirm.value = false
}

/** Native window.confirm is unreliable under Tauri fullscreen + always-on-top. */
function submit() {
  if (!session.selected) return
  if (busy.value) return
  if (examFrozen.value) {
    presentAlert(
      'error',
      'Centre unreachable',
      'Centre server is unreachable. Exam is paused until it reconnects.',
    )
    return
  }
  if (timerExpired.value) {
    void confirmSubmit()
    return
  }
  clearAlert()
  showSubmitConfirm.value = true
}

async function confirmSubmit() {
  if (!session.selected) return
  if (busy.value) return
  if (examFrozen.value) {
    showSubmitConfirm.value = false
    presentAlert(
      'error',
      'Centre unreachable',
      'Centre server is unreachable. Exam is paused until it reconnects.',
    )
    return
  }
  showSubmitConfirm.value = false
  busy.value = true
  presentAlert('busy', 'Submitting', 'Sending your answers to the centre…')
  const answersPayload = JSON.parse(JSON.stringify(session.answers || {})) as Record<string, string>
  try {
    stopCountdown()
    await invoke('submit_exam', {
      packageId: session.selected.package_id,
      candidateNumber: session.candidate_number,
      answers: answersPayload,
      markedForReview: markedForReviewList(),
    })
    await finishExamAndLogout(
      timerExpired.value
        ? 'Time expired — your answers were submitted. Sign in for the next candidate.'
        : 'Submission accepted. Candidate signed out — ready for the next login.',
    )
  } catch (e) {
    presentAlert('error', 'Submission failed', e)
  } finally {
    busy.value = false
  }
}

function optionLabel(opt: any) {
  return opt.label || opt.key || opt.id || '?'
}

function optionText(opt: any) {
  return opt.content || opt.text || opt.label || ''
}

function itemKey(item: any, idx: number) {
  return String(item.id || item.question_id || item.question?.id || idx)
}

function stem(item: any) {
  return item.question?.stem || item.stem || item.content || 'Question'
}

function optionsOf(item: any) {
  return item?.question?.options || item?.options || []
}

function isAnswered(idx: number) {
  const q = questions.value[idx]
  if (!q) return false
  return String(session.answers[itemKey(q, idx)] || '').trim().length > 0
}

/** Prefer short code when profile values look like "CODE · Name" or "ND1 · ND1". */
function profileParts(value: unknown): { code: string; name: string } {
  const raw = String(value || '').trim()
  if (!raw) return { code: '', name: '' }
  const parts = raw.split(/\s*[·•|]\s*/).map((p) => p.trim()).filter(Boolean)
  if (parts.length >= 2) {
    const code = parts[0]
    const name = parts.slice(1).join(' · ')
    if (name.toLowerCase() === code.toLowerCase()) return { code, name: '' }
    return { code, name }
  }
  return { code: raw, name: '' }
}

function profilePrimary(value: unknown) {
  return profileParts(value).code
}

function profileSecondary(value: unknown) {
  return profileParts(value).name
}

function examDurationLabel(exam: any) {
  const n = Number(exam?.duration_minutes)
  if (!Number.isFinite(n) || n <= 0) return null
  return `${n} min`
}

function examAttemptStatus(exam: any) {
  return String(exam?.candidate?.attempt_status || exam?.attempt_status || '')
    .trim()
    .toLowerCase()
}

function examAttemptsExhausted(exam: any) {
  if (exam?.attempts_exhausted === true) return true
  if (exam?.can_start === false && ['ended', 'submitted'].includes(examAttemptStatus(exam))) {
    return true
  }
  return false
}

function examCanStart(exam: any) {
  if (exam?.can_start === false) return false
  if (exam?.locked === true || exam?.candidate?.locked === true) return false
  if (examAttemptsExhausted(exam)) return false
  return true
}

function examReadinessLabel(exam: any) {
  if (examAttemptsExhausted(exam) || ['ended', 'submitted'].includes(examAttemptStatus(exam))) {
    return 'Submitted'
  }
  if (exam?.candidate?.locked || exam?.locked) return 'Locked'
  if (exam?.can_resume || ['in_progress', 'locked'].includes(examAttemptStatus(exam))) {
    return 'In progress'
  }
  const raw = String(exam?.readiness || '').trim().toLowerCase()
  if (raw === 'ready') return 'Ready'
  if (raw === 'in_progress' || raw === 'in-progress') return 'In progress'
  if (raw === 'closed') return 'Closed'
  if (!raw) return 'Available'
  return raw.replace(/_/g, ' ')
}

function examReadinessTone(exam: any) {
  if (examAttemptsExhausted(exam) || ['ended', 'submitted'].includes(examAttemptStatus(exam))) {
    return 'done'
  }
  if (exam?.candidate?.locked || exam?.locked) return 'muted'
  const raw = String(exam?.readiness || '').trim().toLowerCase()
  if (raw === 'ready' || raw === 'in_progress' || raw === 'in-progress') return 'ok'
  if (raw === 'closed') return 'muted'
  return 'neutral'
}

function examActionLabel(exam: any) {
  if (examAttemptsExhausted(exam) || ['ended', 'submitted'].includes(examAttemptStatus(exam))) {
    return 'Submitted'
  }
  if (exam?.can_resume || ['in_progress', 'locked'].includes(examAttemptStatus(exam))) {
    return 'Continue'
  }
  return 'Start'
}

function goQuestion(idx: number) {
  if (examFrozen.value) return
  if (idx < 0 || idx >= questions.value.length) return
  currentIndex.value = idx
  scheduleAutosave()
  void nextTick(revealCurrentChip)
}

function revealCurrentChip() {
  const chip = document.querySelector<HTMLElement>('.q-chip.current')
  const scroller = chip?.parentElement
  if (!chip || !scroller) return
  const chipRect = chip.getBoundingClientRect()
  const box = scroller.getBoundingClientRect()
  if (chipRect.left < box.left) scroller.scrollLeft -= box.left - chipRect.left
  else if (chipRect.right > box.right) scroller.scrollLeft += chipRect.right - box.right
  if (chipRect.top < box.top) scroller.scrollTop -= box.top - chipRect.top
  else if (chipRect.bottom > box.bottom) scroller.scrollTop += chipRect.bottom - box.bottom
}

function selectOptionByKey(letter: string) {
  const q = currentQuestion.value
  if (!q || step.value !== 'exam' || examFrozen.value) return false
  const opts = optionsOf(q)
  const match = opts.find((opt: any) => optionLabel(opt).toUpperCase() === letter.toUpperCase())
  if (!match) return false
  session.answers[itemKey(q, currentIndex.value)] = optionLabel(match)
  scheduleAutosave()
  return true
}

function onExamKeydown(e: KeyboardEvent) {
  if (step.value !== 'exam') return
  if (examFrozen.value) {
    e.preventDefault()
    return
  }
  const target = e.target as HTMLElement | null
  const tag = target?.tagName || ''
  if (tag === 'TEXTAREA' || tag === 'INPUT' || target?.isContentEditable) return

  if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
    e.preventDefault()
    goQuestion(currentIndex.value + 1)
    return
  }
  if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
    e.preventDefault()
    goQuestion(currentIndex.value - 1)
    return
  }
  if (/^[a-zA-Z]$/.test(e.key) && selectOptionByKey(e.key)) {
    e.preventDefault()
  }
}

async function resetToLogin() {
  clearScheduledAutosave()
  stopCountdown()
  stopAttendanceCamera()
  countdownPausedForFreeze = false
  timeoutSubmitStarted = false
  showSubmitConfirm.value = false
  centreOnline.value = true
  connectivityFailStreak = 0
  try {
    await invoke('candidate_logout')
  } catch {
    /* best-effort: occupancy clears on next login or stale heartbeat */
  }
  step.value = 'login'
  session.candidate_number = ''
  session.candidate_name = ''
  session.exams = []
  session.selected = null
  session.paper = null
  session.profile = null
  session.answers = {}
  session.markedForReview = {}
  session.extra_minutes = 0
  session.session_started_at = null
  currentIndex.value = 0
  remainingSeconds.value = 0
  timerExpired.value = false
  saveStatus.value = 'idle'
  loginForm.candidate_number = ''
  loginForm.password = ''
  showPassword.value = false
  showCentreSetup.value = false
  notice.value = ''
  error.value = ''
  clearAlert()
  camStatus.value = 'idle'
  camHint.value = ''
  examChromeActive.value = false
}
</script>

<template>
  <div
    class="shell"
    :class="{
      'is-exam': step === 'exam',
      'is-instructions': step === 'instructions',
      'is-picker': step === 'exams',
      'is-plain': step === 'login' || step === 'done',
    }"
  >
    <UpdateGate />
    <!-- LOGIN -->
    <section v-if="step === 'login'" class="login-page">
      <div class="login-backdrop" aria-hidden="true">
        <img
          class="login-bg-image"
          src="/backgrounds/abstract-blue-gradient-waves.png"
          alt=""
        />
      </div>
      <div class="login-stack">
        <div class="login-card">
          <header class="login-hero">
            <div class="login-brand" aria-hidden="true">
              <svg viewBox="0 0 24 24" width="26" height="26" fill="none">
                <path
                  d="M3 8.5 12 4l9 4.5-9 4.5L3 8.5Z"
                  fill="currentColor"
                  opacity="0.18"
                />
                <path
                  d="M3 8.5 12 4l9 4.5-9 4.5L3 8.5Z"
                  stroke="currentColor"
                  stroke-width="1.8"
                  stroke-linejoin="round"
                />
                <path
                  d="M6.5 11.2v4.1c0 .5 2.4 2.2 5.5 2.2s5.5-1.7 5.5-2.2v-4.1"
                  stroke="currentColor"
                  stroke-width="1.8"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                />
                <path d="M21 9.2v5.2" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" />
              </svg>
            </div>
            <p class="login-kicker"><span>Candidate Client</span></p>
            <h1 class="login-centre-title">
              <span
                v-for="(line, idx) in loginCentreLines"
                :key="idx"
                class="login-centre-line"
                :class="{ 'is-primary': idx === 0 && loginCentreLines.length > 1 }"
              >
                {{ line }}
              </span>
            </h1>
          </header>

          <div class="login-card-head">
            <h2>Sign in</h2>
            <p class="hint">Enter your candidate number and password (your first name).</p>
          </div>

          <div class="login-fields">
            <label class="login-field">
              <span>Candidate number</span>
              <div class="login-input">
                <span class="login-input-icon" aria-hidden="true">
                  <svg viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <circle cx="12" cy="8" r="3.2" stroke="currentColor" stroke-width="1.75" />
                    <path
                      d="M5.4 19.1c.75-3.15 3.25-4.9 6.6-4.9s5.85 1.75 6.6 4.9"
                      stroke="currentColor"
                      stroke-width="1.75"
                      stroke-linecap="round"
                    />
                  </svg>
                </span>
                <input
                  v-model="loginForm.candidate_number"
                  class="control"
                  autocomplete="username"
                  placeholder="Candidate number"
                  @keydown.enter="doLogin"
                />
              </div>
            </label>

            <label class="login-field">
              <span>Password</span>
              <div class="login-input has-action">
                <span class="login-input-icon" aria-hidden="true">
                  <svg viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <rect
                      x="5"
                      y="10.4"
                      width="14"
                      height="9.4"
                      rx="2.2"
                      stroke="currentColor"
                      stroke-width="1.75"
                    />
                    <path
                      d="M8.4 10.4V8.1a3.6 3.6 0 0 1 7.2 0v2.3"
                      stroke="currentColor"
                      stroke-width="1.75"
                      stroke-linecap="round"
                    />
                  </svg>
                </span>
                <input
                  v-model="loginForm.password"
                  class="control"
                  :type="showPassword ? 'text' : 'password'"
                  autocomplete="current-password"
                  placeholder="First name"
                  @keydown.enter="doLogin"
                />
                <button
                  type="button"
                  class="login-input-action"
                  :aria-label="showPassword ? 'Hide password' : 'Show password'"
                  @click="showPassword = !showPassword"
                >
                  <svg v-if="!showPassword" viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <path
                      d="M2.5 12S6.2 6.5 12 6.5 21.5 12 21.5 12 17.8 17.5 12 17.5 2.5 12 2.5 12Z"
                      stroke="currentColor"
                      stroke-width="1.75"
                      stroke-linejoin="round"
                    />
                    <circle cx="12" cy="12" r="2.55" stroke="currentColor" stroke-width="1.75" />
                  </svg>
                  <svg v-else viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <path
                      d="m4 4 16 16"
                      stroke="currentColor"
                      stroke-width="1.75"
                      stroke-linecap="round"
                    />
                    <path
                      d="M9.9 9.9A2.55 2.55 0 0 0 12 14.55M14.1 14.1A2.55 2.55 0 0 0 12 9.45"
                      stroke="currentColor"
                      stroke-width="1.75"
                      stroke-linecap="round"
                    />
                    <path
                      d="M6.4 6.85C4.25 8.35 2.5 12 2.5 12S6.2 17.5 12 17.5c1.45 0 2.8-.28 3.95-.75M17.55 15.35c1.85-1.25 3.4-3.35 3.95-3.35 0 0-3.7-5.5-9.5-5.5-.95 0-1.85.12-2.7.35"
                      stroke="currentColor"
                      stroke-width="1.75"
                      stroke-linecap="round"
                      stroke-linejoin="round"
                    />
                  </svg>
                </button>
              </div>
            </label>
          </div>

          <button
            type="button"
            class="btn primary login-submit"
            :disabled="busy || !loginForm.candidate_number.trim() || !loginForm.password.trim()"
            @click="doLogin"
          >
            <svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true">
              <path
                d="M14 4.5h3.5A2 2 0 0 1 19.5 6.5v11a2 2 0 0 1-2 2H14"
                stroke="currentColor"
                stroke-width="1.85"
                stroke-linecap="round"
              />
              <path
                d="M10.5 7.5 15 12l-4.5 4.5M15 12H5"
                stroke="currentColor"
                stroke-width="1.85"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
            {{ busy ? 'Signing in…' : 'Sign in' }}
          </button>

          <button type="button" class="setup-toggle" @click="showCentreSetup = !showCentreSetup">
            {{ showCentreSetup ? 'Hide centre setup' : 'Centre setup (technicians)' }}
          </button>

          <div v-if="showCentreSetup" class="setup">
            <label class="login-field">
              <span>Runtime URL</span>
              <div class="login-input plain">
                <input
                  v-model="config.runtime_base_url"
                  class="control"
                  placeholder="http://192.168.10.1:9080"
                />
              </div>
            </label>
            <button type="button" class="btn secondary login-setup-save" :disabled="busy" @click="saveCentreUrl">
              Save &amp; connect
            </button>
          </div>
        </div>
      </div>
    </section>

    <!-- EXAM PICKER (only if multiple) -->
    <section v-else-if="step === 'exams'" class="picker-page">
      <div class="picker-backdrop" aria-hidden="true">
        <img
          class="picker-bg-image"
          src="/backgrounds/abstract-blue-gradient-waves.png"
          alt=""
        />
      </div>
      <div class="picker-stack">
        <header class="picker-hero">
          <div class="picker-brand" aria-hidden="true">
            <svg viewBox="0 0 24 24" width="26" height="26" fill="none">
              <path
                d="M3 8.5 12 4l9 4.5-9 4.5L3 8.5Z"
                fill="currentColor"
                opacity="0.18"
              />
              <path
                d="M3 8.5 12 4l9 4.5-9 4.5L3 8.5Z"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linejoin="round"
              />
              <path
                d="M6.5 11.2v4.1c0 .5 2.4 2.2 5.5 2.2s5.5-1.7 5.5-2.2v-4.1"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
              <path d="M21 9.2v5.2" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" />
            </svg>
          </div>
          <h1>Choose Your Paper</h1>
          <p class="picker-centre">{{ config.centre_name || 'Examination centre' }}</p>
        </header>

        <div class="picker-profile">
          <div class="picker-avatar" aria-hidden="true">{{ initials }}</div>
          <div class="picker-identity-text">
            <strong>{{ session.candidate_name || 'Candidate' }}</strong>
            <span class="mono">{{ session.candidate_number }}</span>
          </div>
          <span class="picker-profile-divider" aria-hidden="true" />
          <span class="picker-profile-icon" aria-hidden="true">
            <svg viewBox="0 0 24 24" width="20" height="20" fill="none">
              <circle cx="12" cy="8" r="3.25" stroke="currentColor" stroke-width="1.7" />
              <path
                d="M5.5 19.2c.7-3.2 3.2-5 6.5-5s5.8 1.8 6.5 5"
                stroke="currentColor"
                stroke-width="1.7"
                stroke-linecap="round"
              />
            </svg>
          </span>
        </div>

        <div v-if="!session.exams.length" class="picker-empty">
          <h2>No papers available</h2>
          <p class="hint">
            Nothing is ready for you at this centre yet. Ask the invigilator, then sign in again.
          </p>
        </div>

        <ul v-else class="exam-list" aria-label="Available examinations">
          <li v-for="(exam, examIdx) in session.exams" :key="exam.package_id" class="exam-pick">
            <div class="exam-pick-icon" :class="examIdx % 2 === 0 ? 'tone-book' : 'tone-cap'" aria-hidden="true">
              <svg v-if="examIdx % 2 === 0" viewBox="0 0 24 24" width="22" height="22" fill="none">
                <path
                  d="M5 5.5A2.5 2.5 0 0 1 7.5 3H19v15.5H7.5A2.5 2.5 0 0 0 5 21"
                  stroke="currentColor"
                  stroke-width="1.7"
                  stroke-linejoin="round"
                />
                <path d="M5 5.5v15.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
                <path d="M9 7.5h6.5M9 11h6.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
              </svg>
              <svg v-else viewBox="0 0 24 24" width="22" height="22" fill="none">
                <path
                  d="M3 8.5 12 4l9 4.5-9 4.5L3 8.5Z"
                  stroke="currentColor"
                  stroke-width="1.7"
                  stroke-linejoin="round"
                />
                <path
                  d="M6.5 11.2v4.1c0 .5 2.4 2.2 5.5 2.2s5.5-1.7 5.5-2.2v-4.1"
                  stroke="currentColor"
                  stroke-width="1.7"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                />
              </svg>
            </div>

            <div class="exam-pick-body">
              <h2>{{ exam.title || 'Examination' }}</h2>
              <p class="exam-pick-meta">
                <span v-if="exam.version">v{{ exam.version }}</span>
                <span v-if="exam.version && examDurationLabel(exam)" class="exam-meta-sep">·</span>
                <span v-if="examDurationLabel(exam)">{{ examDurationLabel(exam) }}</span>
              </p>
            </div>

            <span class="exam-status" :class="`tone-${examReadinessTone(exam)}`">
              <svg
                v-if="examReadinessTone(exam) === 'ok'"
                viewBox="0 0 24 24"
                width="14"
                height="14"
                fill="none"
                aria-hidden="true"
              >
                <path
                  d="m6.5 12.2 3.2 3.2 7.3-7.4"
                  stroke="currentColor"
                  stroke-width="2.2"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                />
              </svg>
              {{ examReadinessLabel(exam) }}
            </span>

            <button
              type="button"
              class="btn primary exam-continue"
              :class="{ secondary: !examCanStart(exam) }"
              :disabled="busy || !examCanStart(exam)"
              @click="openExam(exam)"
            >
              {{
                busy && session.selected?.package_id === exam.package_id
                  ? 'Opening…'
                  : examActionLabel(exam)
              }}
              <svg
                v-if="examCanStart(exam)"
                viewBox="0 0 24 24"
                width="16"
                height="16"
                fill="none"
                aria-hidden="true"
              >
                <path
                  d="M9 5.5 15.5 12 9 18.5"
                  stroke="currentColor"
                  stroke-width="2.2"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                />
              </svg>
            </button>
          </li>
        </ul>

        <button type="button" class="picker-signout" @click="resetToLogin">
          <svg viewBox="0 0 24 24" width="16" height="16" fill="none" aria-hidden="true">
            <path
              d="M14 4.5h4.5A1.5 1.5 0 0 1 20 6v12a1.5 1.5 0 0 1-1.5 1.5H14"
              stroke="currentColor"
              stroke-width="1.7"
              stroke-linecap="round"
            />
            <path
              d="M10.5 16.5 7 12l3.5-4.5M7 12h10"
              stroke="currentColor"
              stroke-width="1.7"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          </svg>
          Sign out
        </button>
      </div>
    </section>

    <!-- FULL-PAGE INSTRUCTIONS -->
    <section v-else-if="step === 'instructions'" class="instructions-page">
      <div class="instructions-backdrop" aria-hidden="true">
        <img
          class="instructions-bg-image"
          src="/backgrounds/abstract-blue-gradient-waves.png"
          alt=""
        />
      </div>

      <header class="instructions-hero">
        <div class="instructions-identity">
          <div class="instructions-brand" aria-hidden="true">
            <svg viewBox="0 0 24 24" fill="none">
              <path
                d="M3 8.5 12 4l9 4.5-9 4.5L3 8.5Z"
                fill="currentColor"
                opacity="0.18"
              />
              <path
                d="M3 8.5 12 4l9 4.5-9 4.5L3 8.5Z"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linejoin="round"
              />
              <path
                d="M6.5 11.2v4.1c0 .5 2.4 2.2 5.5 2.2s5.5-1.7 5.5-2.2v-4.1"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
              <path d="M21 9.2v5.2" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" />
            </svg>
          </div>
          <div class="instructions-identity-text">
            <p class="instructions-centre">{{ config.centre_name || 'Examination centre' }}</p>
            <h1>{{ examTitle }}</h1>
          </div>
        </div>

        <div class="instructions-candidate" aria-label="Candidate information">
          <div class="instructions-candidate-avatar" aria-hidden="true">
            <img v-if="photoUrl" :src="photoUrl" alt="" />
            <span v-else>{{ initials }}</span>
          </div>
          <div class="instructions-candidate-text">
            <span class="instructions-candidate-label">Candidate</span>
            <strong>{{ session.candidate_name || session.profile?.candidate_name || 'Candidate' }}</strong>
            <span class="mono">{{ session.candidate_number }}</span>
          </div>
          <ul class="instructions-meta" aria-label="Exam details">
            <li v-if="durationMinutes">
              <svg viewBox="0 0 24 24" width="15" height="15" fill="none" aria-hidden="true">
                <circle cx="12" cy="12" r="8" stroke="currentColor" stroke-width="1.7" />
                <path d="M12 8v4.5l3 1.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
              </svg>
              {{ durationMinutes }} minutes
            </li>
            <li v-if="marksLabel">
              <svg viewBox="0 0 24 24" width="15" height="15" fill="none" aria-hidden="true">
                <path d="M7 7h10v10H7z" stroke="currentColor" stroke-width="1.7" />
                <path d="M9.5 4.5h5M9.5 19.5h5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
              </svg>
              {{ marksLabel }}
            </li>
            <li v-if="questions.length">
              <svg viewBox="0 0 24 24" width="15" height="15" fill="none" aria-hidden="true">
                <path d="M7 4.5h10A1.5 1.5 0 0 1 18.5 6v12A1.5 1.5 0 0 1 17 19.5H7A1.5 1.5 0 0 1 5.5 18V6A1.5 1.5 0 0 1 7 4.5Z" stroke="currentColor" stroke-width="1.7" />
                <path d="M9 9h6M9 12.5h6M9 16h4" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
              </svg>
              {{ questions.length }} questions
            </li>
          </ul>
        </div>
      </header>

      <div class="instructions-panel">
        <article class="instructions-card">
          <header class="instructions-card-head">
            <div class="instructions-card-icon" aria-hidden="true">
              <svg viewBox="0 0 24 24" width="18" height="18" fill="none">
                <path d="M8 4.5h8.5A1.5 1.5 0 0 1 18 6v13.5l-3-1.5-3 1.5-3-1.5-3 1.5V6A1.5 1.5 0 0 1 8 4.5Z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" />
                <path d="M10 9h4.5M10 12.5h4.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
              </svg>
            </div>
            <div>
              <h2>Instructions</h2>
              <p>Please read and follow the instructions below carefully before starting the exam.</p>
            </div>
          </header>

          <div class="instructions-grid">
            <div class="instructions-art" aria-hidden="true">
              <svg viewBox="0 0 280 220" class="instructions-art-svg">
                <defs>
                  <linearGradient id="monitorGrad" x1="0" y1="0" x2="1" y2="1">
                    <stop offset="0%" stop-color="#edf4ff" />
                    <stop offset="100%" stop-color="#d7e8ff" />
                  </linearGradient>
                </defs>
                <rect x="48" y="28" width="170" height="120" rx="14" fill="url(#monitorGrad)" stroke="#7eb0ff" stroke-width="3" />
                <rect x="62" y="42" width="142" height="82" rx="8" fill="#fff" />
                <circle cx="78" cy="62" r="7" fill="#22c55e" />
                <path d="M74.8 62.2 77.2 64.6 82 59.8" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
                <rect x="92" y="57" width="88" height="8" rx="4" fill="#dbe7f8" />
                <circle cx="78" cy="84" r="7" fill="#22c55e" />
                <path d="M74.8 84.2 77.2 86.6 82 81.8" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
                <rect x="92" y="79" width="72" height="8" rx="4" fill="#dbe7f8" />
                <circle cx="78" cy="106" r="7" fill="#22c55e" />
                <path d="M74.8 106.2 77.2 108.6 82 103.8" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
                <rect x="92" y="101" width="96" height="8" rx="4" fill="#dbe7f8" />
                <rect x="108" y="148" width="50" height="10" rx="3" fill="#9ec2f5" />
                <rect x="88" y="158" width="90" height="12" rx="4" fill="#7aa8ea" />
                <g transform="translate(188 18)">
                  <path d="M8 18 28 8l20 10-20 10L8 18Z" fill="#1a73ff" />
                  <path d="M14 23v8c0 1 4.5 3.5 14 3.5s14-2.5 14-3.5v-8" stroke="#0a4fcc" stroke-width="2" fill="none" />
                </g>
                <rect x="42" y="168" width="34" height="8" rx="2" fill="#c08457" transform="rotate(-8 42 168)" />
                <rect x="52" y="176" width="34" height="8" rx="2" fill="#a16207" transform="rotate(-4 52 176)" />
                <rect x="60" y="184" width="34" height="8" rx="2" fill="#854d0e" />
              </svg>
            </div>

            <ol class="instructions-list">
              <li v-for="(stepItem, idx) in instructionSteps" :key="idx">
                <span class="instructions-num">{{ idx + 1 }}</span>
                <span class="instructions-step-icon" aria-hidden="true">
                  <svg v-if="stepItem.icon === 'book'" viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <path d="M5 5.5A2.5 2.5 0 0 1 7.5 3H19v15.5H7.5A2.5 2.5 0 0 0 5 21" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" />
                    <path d="M5 5.5v15.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
                  </svg>
                  <svg v-else-if="stepItem.icon === 'swap'" viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <path d="M7 8h11l-2.5-2.5M17 16H6l2.5 2.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
                  </svg>
                  <svg v-else-if="stepItem.icon === 'cloud'" viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <path d="M8 17.5h9a3.5 3.5 0 0 0 .4-7 5 5 0 0 0-9.6-1.4A3.5 3.5 0 0 0 8 17.5Z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" />
                    <path d="m10.2 13.2 1.8 1.8 3.4-3.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
                  </svg>
                  <svg v-else-if="stepItem.icon === 'ban'" viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <circle cx="12" cy="12" r="8" stroke="currentColor" stroke-width="1.7" />
                    <path d="M7.2 7.2 16.8 16.8" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
                  </svg>
                  <svg v-else viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <path d="M4.5 11.5 19 5.5l-4.2 13.2-3.1-4.8L4.5 11.5Z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" />
                  </svg>
                </span>
                <span class="instructions-step-text" v-html="stepItem.html" />
              </li>
            </ol>
          </div>

          <section class="instructions-guide" aria-label="Exam guide">
            <h3>Before you start</h3>
            <div class="instructions-guide-grid">
              <article
                v-for="item in instructionGuide"
                :key="item.key"
                class="instructions-guide-card"
                :class="`tone-${item.key}`"
              >
                <div class="instructions-guide-icon" aria-hidden="true">
                  <svg v-if="item.key === 'timer'" viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <circle cx="12" cy="12" r="8" stroke="currentColor" stroke-width="1.7" />
                    <path d="M12 8v4.5l3 1.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
                  </svg>
                  <svg v-else-if="item.key === 'keys'" viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <rect x="3.5" y="6.5" width="17" height="11" rx="2" stroke="currentColor" stroke-width="1.7" />
                    <path d="M7 15h2.2M11 15h2M15 15h2.2M7.5 10.5h1.8M11.1 10.5h1.8M14.7 10.5h1.8" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
                  </svg>
                  <svg v-else viewBox="0 0 24 24" width="18" height="18" fill="none">
                    <path d="M7 3.8h7.2L19 8.6V20.2H7V3.8Z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" />
                    <path d="M14 3.8v5h5M9.5 13h5M9.5 16.5h3.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
                  </svg>
                </div>
                <div>
                  <h4>{{ item.title }}</h4>
                  <p v-html="item.html" />
                </div>
              </article>
            </div>
            <ul class="instructions-shortcut-keys" aria-label="Shortcut keys">
              <li><kbd>←</kbd><kbd>→</kbd> Navigate</li>
              <li><kbd>↑</kbd><kbd>↓</kbd> Navigate</li>
              <li><kbd>A</kbd><kbd>B</kbd><kbd>C</kbd><kbd>D</kbd> Answer</li>
              <li><span class="chip">Submit Exam</span> Finish</li>
            </ul>
          </section>
        </article>

        <footer class="instructions-footer">
          <button
            v-if="session.exams.length > 1"
            type="button"
            class="btn instructions-back"
            @click="step = 'exams'"
          >
            <svg viewBox="0 0 24 24" width="16" height="16" fill="none" aria-hidden="true">
              <path d="M15 5.5 8.5 12 15 18.5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
            Back
          </button>
          <button type="button" class="btn primary instructions-start" :disabled="busy" @click="beginExam">
            Start exam
            <svg viewBox="0 0 24 24" width="16" height="16" fill="none" aria-hidden="true">
              <path d="M9 5.5 15.5 12 9 18.5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
            </svg>
          </button>
        </footer>
      </div>
    </section>

    <!-- EXAM: one question at a time + sidebar navigator -->
    <section v-else-if="step === 'exam'" class="exam-layout" :class="{ 'is-frozen': examFrozen }">
      <div
        v-if="examFrozen"
        class="centre-freeze"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="centre-freeze-title"
        aria-describedby="centre-freeze-copy"
      >
        <div class="centre-freeze-card">
          <div class="centre-freeze-icon" aria-hidden="true">
            <svg viewBox="0 0 24 24" width="28" height="28" fill="none">
              <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="1.8" />
              <path d="M12 7.5v5.2" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" />
              <circle cx="12" cy="16.2" r="1" fill="currentColor" />
            </svg>
          </div>
          <h2 id="centre-freeze-title">Centre server unreachable</h2>
          <p id="centre-freeze-copy">
            The exam is paused. Answering and navigation are locked until the centre server reconnects.
          </p>
          <p class="centre-freeze-meta mono">{{ config.runtime_base_url || 'Centre Runtime' }}</p>
          <p class="centre-freeze-timer">
            Time remaining: <strong>{{ timerDisplay }}</strong>
            <span>(paused)</span>
          </p>
          <p class="centre-freeze-hint">Waiting to reconnect…</p>
        </div>
      </div>
      <aside class="sidebar" :inert="examFrozen || undefined">
        <div class="sidebar-top">
          <div class="profile profile-card">
            <div class="photo" aria-hidden="true">
              <img v-if="photoUrl" :src="photoUrl" alt="" />
              <span v-else>{{ initials }}</span>
              <i class="photo-status" />
            </div>
            <div class="profile-text">
              <strong>{{ session.profile?.candidate_name || session.candidate_name }}</strong>
              <span class="mono">{{ session.candidate_number }}</span>
            </div>
          </div>

          <ul class="details details-card" aria-label="Candidate details">
            <li v-if="session.profile?.programme">
              <span class="detail-icon" aria-hidden="true">
                <svg viewBox="0 0 24 24" width="22" height="22" fill="none">
                  <path d="M22 10v6M2 10l10-5 10 5-10 5-10-5Z" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
                  <path d="M6 12v5c0 1.7 2.7 3 6 3s6-1.3 6-3v-5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
              </span>
              <span>
                <em>Programme</em>
                <strong
                  class="detail-code"
                  :title="profileSecondary(session.profile.programme) || undefined"
                >{{ profilePrimary(session.profile.programme) }}</strong>
              </span>
            </li>
            <li v-if="session.profile?.level">
              <span class="detail-icon" aria-hidden="true">
                <svg viewBox="0 0 24 24" width="22" height="22" fill="none">
                  <path d="M12 2 2 7l10 5 10-5-10-5Z" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" />
                  <path d="M2 12l10 5 10-5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
                  <path d="M2 17l10 5 10-5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
              </span>
              <span>
                <em>Level</em>
                <strong class="detail-code">{{ profilePrimary(session.profile.level) }}</strong>
              </span>
            </li>
            <li v-if="durationMinutes">
              <span class="detail-icon" aria-hidden="true">
                <svg viewBox="0 0 24 24" width="22" height="22" fill="none">
                  <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="1.8" />
                  <path d="M12 7v5l3.5 2" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
              </span>
              <span>
                <em>Duration</em>
                <strong>
                  {{ allottedMinutes }} minutes
                  <span v-if="session.extra_minutes" class="detail-extra">+{{ session.extra_minutes }}</span>
                </strong>
              </span>
            </li>
          </ul>
        </div>

        <div class="q-nav" aria-label="Question navigation">
          <div class="q-nav-head">
            <strong class="q-nav-title">Questions</strong>
            <span class="q-nav-count">{{ answeredCount }}/{{ questions.length }} answered</span>
          </div>
          <div class="q-progress" aria-hidden="true">
            <span class="q-progress-fill" :style="{ width: `${answerProgress}%` }" />
          </div>
          <div v-if="!questions.length" class="faint pad-sm">No questions loaded yet.</div>
          <div v-else class="q-grid">
            <button
              v-for="(_, idx) in questions"
              :key="idx"
              type="button"
              class="q-chip"
              :class="{
                current: idx === currentIndex,
                answered: isAnswered(idx) && idx !== currentIndex && !isMarkedForReview(idx),
                review: isMarkedForReview(idx) && idx !== currentIndex,
              }"
              :aria-current="idx === currentIndex ? 'true' : undefined"
              :aria-label="`Question ${idx + 1}${isAnswered(idx) ? ', answered' : ', unanswered'}${isMarkedForReview(idx) ? ', marked for review' : ''}`"
              @click="goQuestion(idx)"
            >
              {{ idx + 1 }}
            </button>
          </div>
          <ul class="q-legend" aria-hidden="true">
            <li><i class="swatch current" /> Current</li>
            <li><i class="swatch answered" /> Answered</li>
            <li><i class="swatch review" /> Review</li>
            <li><i class="swatch open" /> Open</li>
          </ul>
          <p class="save-status" aria-live="polite">
            <template v-if="saveStatus === 'saving'">Saving…</template>
            <template v-else-if="saveStatus === 'saved'">Answers saved</template>
            <template v-else-if="saveStatus === 'pending'">Saved locally — will retry</template>
            <template v-else-if="saveStatus === 'error'">Save failed</template>
            <template v-else-if="reviewCount">{{ reviewCount }} marked for review</template>
          </p>
        </div>

        <div
          v-if="attendanceCameraEnabled"
          class="cam-strip"
          aria-label="Attendance camera"
        >
          <div class="cam-strip-head">
            <strong>Attendance camera</strong>
            <span
              class="cam-chip"
              :class="{
                live: camStatus === 'live',
                busy: camStatus === 'starting' || camStatus === 'capturing',
                off: camStatus === 'unavailable' || camStatus === 'idle',
              }"
            >
              <template v-if="camStatus === 'live'">Live</template>
              <template v-else-if="camStatus === 'capturing'">Capturing…</template>
              <template v-else-if="camStatus === 'starting'">Starting…</template>
              <template v-else-if="camStatus === 'unavailable'">Unavailable</template>
              <template v-else>Off</template>
            </span>
          </div>
          <div class="cam-frame">
            <video
              ref="camVideoRef"
              class="cam-video"
              :class="{ 'is-hidden': camStatus !== 'live' && camStatus !== 'capturing' }"
              playsinline
              muted
              autoplay
            />
            <div
              v-if="camStatus !== 'live' && camStatus !== 'capturing'"
              class="cam-placeholder"
            >
              <span v-if="camStatus === 'starting'">Requesting camera…</span>
              <span v-else-if="camStatus === 'unavailable'">No camera</span>
              <span v-else>Camera idle</span>
            </div>
          </div>
          <p v-if="camHint" class="cam-hint">{{ camHint }}</p>
        </div>

      </aside>

      <main class="exam-main" :inert="examFrozen || undefined">
        <div class="exam-backdrop" aria-hidden="true">
          <img
            class="exam-bg-image"
            src="/backgrounds/abstract-blue-gradient-waves.png"
            alt=""
          />
        </div>

        <header class="exam-main-bar">
          <div class="exam-main-brand" aria-hidden="true">
            <svg viewBox="0 0 24 24" width="20" height="20" fill="none">
              <path
                d="M3 8.5 12 4l9 4.5-9 4.5L3 8.5Z"
                fill="currentColor"
                opacity="0.22"
              />
              <path
                d="M3 8.5 12 4l9 4.5-9 4.5L3 8.5Z"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linejoin="round"
              />
              <path
                d="M6.5 11.2v4.1c0 .5 2.4 2.2 5.5 2.2s5.5-1.7 5.5-2.2v-4.1"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
              <path d="M21 9.2v5.2" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" />
            </svg>
          </div>
          <span class="exam-main-divider" aria-hidden="true" />
          <div class="exam-main-title">
            <h2>{{ config.centre_name || 'Examination centre' }}</h2>
            <p class="exam-main-meta">{{ examTitle }}</p>
          </div>
          <div class="exam-main-actions">
            <div
              class="timer-pill"
              :class="[timerTone, { urgent: timerAlmostUp }]"
              aria-live="polite"
              :title="timerAlmostUp ? 'Time almost up' : 'Time remaining'"
              role="timer"
              :aria-valuenow="timeProgress"
              aria-valuemin="0"
              aria-valuemax="100"
            >
              <svg viewBox="0 0 24 24" width="16" height="16" fill="none" aria-hidden="true">
                <circle cx="12" cy="12" r="8" stroke="currentColor" stroke-width="1.7" />
                <path d="M12 8v4.5l3 1.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" />
              </svg>
              <span class="timer-pill-label">
                {{ timerExpired ? 'Time up' : timerAlmostUp ? 'Almost up' : 'Time Left' }}:
              </span>
              <strong :class="{ 'timer-blink': timerAlmostUp }">{{ timerDisplay }}</strong>
            </div>
            <button type="button" class="btn danger submit-exam" :disabled="busy" @click="submit">
              <svg viewBox="0 0 24 24" width="15" height="15" fill="none" aria-hidden="true">
                <path d="M7 3.8h7.2L19 8.6V20.2H7V3.8Z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" />
                <path d="M14 3.8v5h5M9.5 13h5M9.5 16.5h3.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
              </svg>
              {{ busy ? 'Submitting…' : 'Submit Exam' }}
            </button>
          </div>
        </header>

        <div class="exam-stage">
          <div v-if="!currentQuestion" class="empty pad">
            Paper has no fixed items yet. You can still submit for connectivity testing.
          </div>

          <article v-else class="question-card" :key="itemKey(currentQuestion, currentIndex)">
            <div class="question-card-head">
              <span class="question-badge">Question {{ currentIndex + 1 }} of {{ questions.length }}</span>
              <span v-if="currentSectionLabel" class="question-section">{{ currentSectionLabel }}</span>
              <span v-if="questionTypeLabel" class="question-type">
                <svg viewBox="0 0 24 24" width="14" height="14" fill="none" aria-hidden="true">
                  <circle cx="12" cy="12" r="7.25" stroke="currentColor" stroke-width="1.7" />
                  <circle cx="12" cy="12" r="3.1" fill="currentColor" />
                </svg>
                {{ questionTypeLabel }}
              </span>
              <button
                type="button"
                class="mark-review"
                :class="{ on: isMarkedForReview(currentIndex) }"
                :aria-pressed="isMarkedForReview(currentIndex) ? 'true' : 'false'"
                @click="toggleMarkForReview"
              >
                {{ isMarkedForReview(currentIndex) ? 'Marked for review' : 'Mark for review' }}
              </button>
            </div>
            <div class="stem" v-html="stem(currentQuestion)" />
            <div
              v-if="currentOptions.length"
              class="opts"
              role="radiogroup"
              :aria-label="`Answers for question ${currentIndex + 1}`"
            >
              <label
                v-for="(opt, idx) in currentOptions"
                :key="opt.id || `${optionLabel(opt)}-${idx}`"
                class="opt"
                :class="{
                  'is-selected':
                    session.answers[itemKey(currentQuestion, currentIndex)] === optionLabel(opt),
                }"
              >
                <input
                  v-model="session.answers[itemKey(currentQuestion, currentIndex)]"
                  type="radio"
                  :name="itemKey(currentQuestion, currentIndex)"
                  :value="optionLabel(opt)"
                />
                <span class="opt-radio" aria-hidden="true" />
                <span class="opt-key">{{ optionLabel(opt) }}</span>
                <span class="opt-text">{{ optionText(opt) }}</span>
              </label>
            </div>
            <textarea
              v-else
              v-model="session.answers[itemKey(currentQuestion, currentIndex)]"
              class="control"
              rows="8"
              placeholder="Type your answer"
            />
          </article>
        </div>

        <footer class="exam-nav">
          <div class="exam-nav-shell">
            <div class="exam-nav-section">
              <button
                type="button"
                class="btn secondary nav-btn"
                :disabled="currentIndex <= 0"
                @click="goQuestion(currentIndex - 1)"
              >
                <svg viewBox="0 0 24 24" width="16" height="16" fill="none" aria-hidden="true">
                  <path d="M14.5 6.5 9 12l5.5 5.5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
                Previous
              </button>
            </div>
            <div class="exam-nav-section exam-nav-mid">
              <div class="nav-progress" aria-live="polite">
                <p class="nav-progress-text">
                  <strong>{{ answeredCount }} of {{ questions.length }} answered</strong>
                  <span v-if="questions.length - answeredCount > 0">
                    {{ questions.length - answeredCount }} left
                  </span>
                  <span v-else class="nav-complete">Ready to submit</span>
                </p>
                <div class="nav-progress-bar" aria-hidden="true">
                  <span :style="{ width: `${answerProgress}%` }" />
                </div>
              </div>
            </div>
            <div class="exam-nav-section">
              <button
                v-if="currentIndex < questions.length - 1"
                type="button"
                class="btn primary nav-btn"
                @click="goQuestion(currentIndex + 1)"
              >
                Next
                <svg viewBox="0 0 24 24" width="16" height="16" fill="none" aria-hidden="true">
                  <path d="M9.5 6.5 15 12l-5.5 5.5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
              </button>
              <button
                v-else
                type="button"
                class="btn danger nav-btn nav-submit"
                :disabled="busy"
                @click="submit"
              >
                {{ busy ? 'Submitting…' : 'Submit' }}
              </button>
            </div>
          </div>
        </footer>
      </main>
    </section>

    <!-- DONE -->
    <section v-else class="card narrow center done-card">
      <h2>Session complete</h2>
      <p class="hint">Your answers were submitted. Wait for invigilator instructions before leaving.</p>
      <button type="button" class="btn secondary" @click="resetToLogin">Sign in another candidate</button>
    </section>

    <div
      v-if="showSubmitConfirm"
      class="submit-confirm"
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="submit-confirm-title"
      aria-describedby="submit-confirm-copy"
      @keydown.escape.prevent="cancelSubmitConfirm"
    >
      <div class="submit-confirm-card">
        <h2 id="submit-confirm-title">Submit your answers?</h2>
        <p id="submit-confirm-copy">
          You cannot continue this exam after submission. Unanswered questions will stay blank.
        </p>
        <div class="submit-confirm-actions">
          <button type="button" class="btn secondary" :disabled="busy" @click="cancelSubmitConfirm">
            Return to exam
          </button>
          <button type="button" class="btn danger" :disabled="busy" @click="confirmSubmit">
            {{ busy ? 'Submitting…' : 'Submit exam' }}
          </button>
        </div>
      </div>
    </div>

    <div
      v-if="showAlert"
      class="app-alert-modal"
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="app-alert-title"
      aria-describedby="app-alert-copy"
      @keydown.escape.prevent="dismissAlert"
    >
      <div
        class="app-alert-card"
        :class="{
          'is-ok': alertKind === 'ok',
          'is-danger': alertKind === 'error',
          'is-busy': alertKind === 'busy',
        }"
      >
        <h2 id="app-alert-title">{{ alertTitle }}</h2>
        <p id="app-alert-copy">{{ alertMessage }}</p>
        <div v-if="alertKind !== 'busy'" class="app-alert-actions">
          <button type="button" class="btn primary" @click="dismissAlert">
            {{ alertKind === 'ok' ? 'Continue' : 'Try again' }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style>
:root {
  --ink: #0b1e4b;
  --muted: #425970;
  --faint: #627790;
  --line: #d5deea;
  --panel: #ffffff;
  --canvas: #e8eef6;
  --azure: #0a6bff;
  --danger: #b4233c;
  --ok: #0f7a4f;
  --sidebar: #071833;
  --sidebar-line: #1a3358;
  --font: "Poppins", "Segoe UI", "Helvetica Neue", system-ui, sans-serif;
  font-family: var(--font);
  color: var(--ink);
  background: var(--canvas);
  font-synthesis: none;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
}
* { box-sizing: border-box; }
html {
  -webkit-tap-highlight-color: transparent;
}
html, body {
  margin: 0;
  overscroll-behavior: none;
}
button, a, .opt, .q-chip, .mark-review {
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
button, .q-chip, .mark-review, .opt {
  -webkit-user-select: none;
  user-select: none;
}
::selection {
  background: color-mix(in srgb, var(--azure) 28%, white);
  color: var(--ink);
}
.shell { min-height: 100vh; min-height: 100dvh; }
.shell.is-plain { padding: 0; }
.shell.is-picker { padding: 0; }
.shell.is-instructions { padding: 0; background: #f4f7fb; }
.shell.is-exam { padding: 0; background: #f7fafc; }
.top { display: flex; justify-content: space-between; gap: 1rem; align-items: flex-start; margin-bottom: 1rem; }
.eyebrow { margin: 0; text-transform: uppercase; letter-spacing: 0.08em; font-size: 0.72rem; color: var(--faint); font-weight: 700; }
h1 { margin: 0.2rem 0 0; font-size: 1.45rem; }
h2 { margin: 0 0 0.5rem; font-size: 1.15rem; }
.mono { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
.banner { padding: 0.7rem 0.9rem; border-radius: 10px; margin: 0 0 1rem; }
.banner.danger { background: #fdeaee; color: var(--danger); }
.banner.ok { background: #e3f6ec; color: var(--ok); }
.banner.inset { margin: 1rem 1.5rem 0; }
.card { background: var(--panel); border: 1px solid var(--line); border-radius: 14px; padding: 1.25rem; box-shadow: 0 10px 28px -18px rgba(11,30,75,0.28); }
.card.narrow { max-width: 28rem; margin: 2rem auto; }
.card.center, .done-card { text-align: center; margin: 4rem auto; }

.login-page {
  position: relative;
  min-height: 100vh;
  min-height: 100dvh;
  display: flex;
  flex-direction: column;
  justify-content: center;
  padding:
    max(1.25rem, env(safe-area-inset-top, 0px))
    max(1.25rem, env(safe-area-inset-right, 0px))
    max(1.25rem, env(safe-area-inset-bottom, 0px))
    max(1.25rem, env(safe-area-inset-left, 0px));
  overflow: auto;
  background: #cfe4f7;
}
.login-backdrop {
  position: absolute;
  inset: 0;
  pointer-events: none;
  overflow: hidden;
}
.login-bg-image {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center;
  display: block;
}
.login-stack {
  position: relative;
  z-index: 1;
  width: min(100%, 28rem);
  margin-inline: auto;
  margin-block: auto;
  display: grid;
  justify-items: stretch;
  gap: 0;
  text-align: center;
}
.login-hero {
  display: grid;
  gap: 0.45rem;
  justify-items: center;
  width: 100%;
  margin-bottom: 1.15rem;
}
.login-brand {
  width: 3.15rem;
  height: 3.15rem;
  border-radius: 0.95rem;
  display: grid;
  place-items: center;
  background: #edf4ff;
  color: #1f6fff;
  border: 1px solid #d7e8ff;
  box-shadow: 0 8px 18px -14px rgba(20, 48, 96, 0.4);
  margin-bottom: 0.2rem;
}
.login-kicker {
  margin: 0;
  width: min(100%, 15.5rem);
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: center;
  gap: 0.7rem;
  text-transform: uppercase;
  letter-spacing: 0.16em;
  font-size: 0.68rem;
  font-weight: 700;
  color: #5d7391;
}
.login-kicker::before,
.login-kicker::after {
  content: "";
  height: 1px;
  background: linear-gradient(90deg, transparent, rgba(93, 115, 145, 0.45), transparent);
}
.login-centre-title {
  margin: 0;
  display: grid;
  justify-items: center;
  gap: 0.05rem;
  width: 100%;
  font-size: clamp(1.35rem, 3vw, 1.7rem);
  letter-spacing: -0.03em;
  line-height: 1.2;
  color: #123157;
  font-weight: 800;
}
.login-centre-line {
  display: block;
  text-wrap: balance;
}
.login-centre-line.is-primary {
  white-space: nowrap;
}
@media (max-width: 420px) {
  .login-centre-line.is-primary {
    white-space: normal;
  }
}
.login-alert {
  margin: 0 0 1rem;
  padding: 0.7rem 0.9rem;
  border-radius: 12px;
  font-size: 0.9rem;
  font-weight: 600;
  text-align: center;
}
.login-alert.is-danger {
  background: #fdeaee;
  color: var(--danger);
  border: 1px solid #f0a8b6;
}
.login-alert.is-ok {
  background: #e7f7ee;
  color: #1a7a4c;
  border: 1px solid #c6ead4;
}
.login-card {
  width: 100%;
  margin: 0;
  justify-self: center;
  text-align: center;
  padding: 1.85rem 1.55rem 1.45rem;
  border-radius: 1.45rem;
  background: rgba(255, 255, 255, 0.97);
  border: 1px solid rgba(255, 255, 255, 0.8);
  box-shadow:
    0 1px 0 rgba(255, 255, 255, 0.9) inset,
    0 24px 50px -28px rgba(20, 49, 90, 0.58);
}
.login-card-head {
  margin: 0 0 1.25rem;
  padding-top: 1.15rem;
  border-top: 1px solid #e6edf5;
}
.login-card h2 {
  margin: 0 0 0.45rem;
  font-size: 1.45rem;
  letter-spacing: -0.025em;
  color: #123157;
  font-weight: 700;
}
.login-card .hint {
  margin: 0 auto;
  max-width: 20rem;
  color: #7b8da6;
  font-size: 0.9rem;
  line-height: 1.45;
  font-weight: 500;
}
.login-fields {
  display: grid;
  gap: 1rem;
  text-align: left;
}
.login-field {
  display: grid;
  gap: 0.42rem;
  margin: 0;
  font-size: 0.8rem;
  font-weight: 700;
  color: #23406a;
}
.login-input {
  position: relative;
  display: grid;
}
.login-input .control {
  width: 100%;
  min-height: 2.5rem;
  border: 1.5px solid #d7e1ee;
  border-radius: 0.75rem;
  padding: 0.45rem 0.75rem 0.45rem 2.35rem;
  font: inherit;
  font-size: 0.92rem;
  color: #14315a;
  background: #fff;
  transition: border-color 160ms ease, box-shadow 160ms ease;
}
.login-input.plain .control {
  padding-left: 0.75rem;
}
.login-input.has-action .control {
  padding-right: 2.4rem;
}
.login-input .control::placeholder {
  color: #9aabbf;
}
.login-input .control:focus {
  outline: none;
  border-color: #4d8fff;
  box-shadow: 0 0 0 4px rgba(26, 115, 255, 0.12);
}
.login-input-icon {
  position: absolute;
  left: 0.7rem;
  top: 50%;
  transform: translateY(-50%);
  color: #2b7bff;
  display: grid;
  place-items: center;
  pointer-events: none;
}
.login-input-action {
  position: absolute;
  right: 0.3rem;
  top: 50%;
  transform: translateY(-50%);
  width: 2rem;
  height: 2rem;
  border: 0;
  border-radius: 0.55rem;
  background: transparent;
  color: #2b7bff;
  display: grid;
  place-items: center;
  cursor: pointer;
  transition: background 140ms ease;
}
.login-input-action:hover {
  background: #edf4ff;
}
.login-input-action:focus-visible {
  outline: 2px solid color-mix(in srgb, var(--azure) 45%, white);
  outline-offset: 1px;
}
.login-submit {
  width: 100%;
  margin-top: 1rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.4rem;
  min-height: 2.4rem;
  padding: 0.55rem 0.9rem;
  border-radius: 0.7rem;
  background: linear-gradient(180deg, #3b8dff 0%, #0a6bff 58%, #0860ea 100%);
  box-shadow: 0 12px 24px -14px rgba(10, 107, 255, 0.85);
  font-size: 0.9rem;
  font-weight: 700;
}
.login-submit:hover:not(:disabled) {
  background: linear-gradient(180deg, #2f80f5 0%, #0858d6 58%, #074fc2 100%);
  filter: none;
}
.login-card .setup-toggle {
  display: inline-block;
  margin-top: 1.05rem;
  background: none;
  border: 0;
  color: #1a73ff;
  font: inherit;
  font-size: 0.88rem;
  font-weight: 650;
  cursor: pointer;
  padding: 0;
  text-decoration: underline;
  text-underline-offset: 0.2em;
}
.login-card .setup-toggle:hover {
  color: #0858d6;
}
.login-card .setup {
  margin-top: 0.95rem;
  padding-top: 0.95rem;
  border-top: 1px solid #e6edf5;
  text-align: left;
}
.login-setup-save {
  width: 100%;
  margin-top: 0.9rem;
}
.hint { color: var(--muted); font-size: 0.92rem; line-height: 1.45; }
label { display: grid; gap: 0.35rem; font-size: 0.82rem; font-weight: 600; color: var(--muted); }
label.mt { margin-top: 0.85rem; }
.control { width: 100%; border: 1px solid var(--line); border-radius: 10px; padding: 0.65rem 0.75rem; font: inherit; color: var(--ink); background: #fff; }
.control:focus { outline: 2px solid color-mix(in srgb, var(--azure) 35%, white); border-color: var(--azure); }
.actions { display: flex; flex-wrap: wrap; gap: 0.6rem; margin-top: 1rem; }
.btn {
  border: 0;
  border-radius: 9px;
  padding: 0.45rem 0.8rem;
  font: inherit;
  font-size: 0.88rem;
  font-weight: 650;
  line-height: 1.2;
  min-height: 2.2rem;
  cursor: pointer;
  transition:
    background 160ms ease,
    border-color 160ms ease,
    color 160ms ease,
    box-shadow 160ms ease,
    transform 140ms ease,
    filter 160ms ease;
}
.btn:disabled { opacity: 0.55; cursor: not-allowed; }
.btn:disabled:hover,
.btn:disabled:active {
  transform: none;
  filter: none;
  box-shadow: none;
}
.btn.primary {
  background: var(--azure);
  color: #fff;
  box-shadow: 0 8px 16px -12px rgba(10, 107, 255, 0.75);
}
.btn.primary:hover:not(:disabled) {
  background: #0858d6;
  box-shadow: 0 12px 22px -12px rgba(10, 107, 255, 0.9);
  filter: brightness(1.03);
}
.btn.primary:active:not(:disabled) {
  transform: translateY(1px);
  background: #074dbb;
  box-shadow: 0 4px 10px -8px rgba(10, 107, 255, 0.7);
}
.btn.secondary {
  background: #e8eef6;
  color: var(--ink);
}
.btn.secondary:hover:not(:disabled) {
  background: #dce6f3;
  box-shadow: 0 8px 16px -14px rgba(17, 40, 82, 0.35);
}
.btn.secondary:active:not(:disabled) {
  transform: translateY(1px);
  background: #d2deec;
}
.btn.danger {
  background: var(--danger);
  color: #fff;
  box-shadow: 0 8px 16px -12px rgba(180, 35, 60, 0.55);
}
.btn.danger:hover:not(:disabled) {
  background: #9a1d34;
  box-shadow: 0 12px 22px -12px rgba(180, 35, 60, 0.7);
}
.btn.danger:active:not(:disabled) {
  transform: translateY(1px);
  background: #86182c;
}
.btn:focus-visible {
  outline: 2px solid color-mix(in srgb, var(--azure) 50%, white);
  outline-offset: 2px;
}
.btn.lg { padding: 0.55rem 1.1rem; font-size: 0.95rem; min-height: 2.4rem; }
.btn.block { width: 100%; margin-top: auto; }
.setup-toggle { margin-top: 1.25rem; background: none; border: 0; color: var(--faint); font: inherit; font-size: 0.8rem; cursor: pointer; padding: 0; text-decoration: underline; }
.setup { margin-top: 0.75rem; display: grid; gap: 0.65rem; padding-top: 0.75rem; border-top: 1px solid var(--line); }
.picker-page {
  position: relative;
  min-height: 100vh;
  min-height: 100dvh;
  display: flex;
  flex-direction: column;
  justify-content: center;
  padding:
    max(1.25rem, env(safe-area-inset-top, 0px))
    max(1.25rem, env(safe-area-inset-right, 0px))
    max(1.5rem, env(safe-area-inset-bottom, 0px))
    max(1.25rem, env(safe-area-inset-left, 0px));
  overflow: auto;
  background: #d7e8f8;
}
.picker-backdrop {
  position: absolute;
  inset: 0;
  pointer-events: none;
  overflow: hidden;
}
.picker-bg-image {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center;
  display: block;
}
.picker-stack {
  position: relative;
  z-index: 1;
  width: min(100%, 34rem);
  margin-inline: auto;
  margin-block: auto;
  display: grid;
  gap: 0.85rem;
  justify-items: stretch;
}
.picker-hero {
  display: grid;
  gap: 0.4rem;
  justify-items: center;
  text-align: center;
  margin-bottom: 0.15rem;
}
.picker-brand {
  width: 3.15rem;
  height: 3.15rem;
  border-radius: 0.95rem;
  display: grid;
  place-items: center;
  background: #fff;
  color: #1f6fff;
  box-shadow:
    0 1px 0 rgba(255, 255, 255, 0.9) inset,
    0 10px 24px -14px rgba(20, 48, 96, 0.45);
  margin-bottom: 0.35rem;
}
.picker-hero h1 {
  margin: 0;
  font-size: clamp(1.7rem, 3.8vw, 2.05rem);
  letter-spacing: -0.03em;
  line-height: 1.15;
  color: #152a4d;
  font-weight: 750;
}
.picker-centre {
  margin: 0;
  color: #6b7c95;
  font-size: 0.98rem;
  line-height: 1.4;
  max-width: 26rem;
}
.picker-profile {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto auto;
  align-items: center;
  gap: 0.75rem;
  padding: 0.7rem 0.9rem 0.7rem 0.7rem;
  border-radius: 1.15rem;
  background: #fff;
  border: 1px solid rgba(190, 205, 224, 0.65);
  box-shadow: 0 14px 30px -22px rgba(17, 40, 82, 0.45);
}
.picker-avatar {
  width: 2.55rem;
  height: 2.55rem;
  border-radius: 999px;
  display: grid;
  place-items: center;
  background: #152a4d;
  color: #fff;
  font-size: 0.82rem;
  font-weight: 750;
  letter-spacing: 0.02em;
  flex: none;
}
.picker-identity-text {
  display: grid;
  gap: 0.08rem;
  text-align: left;
  min-width: 0;
}
.picker-identity-text strong {
  font-size: 0.98rem;
  line-height: 1.2;
  color: #152a4d;
}
.picker-identity-text .mono {
  color: #7a8ba3;
  font-size: 0.78rem;
}
.picker-profile-divider {
  width: 1px;
  align-self: stretch;
  background: #e1e8f1;
  margin: 0.2rem 0;
}
.picker-profile-icon {
  color: #8fa0b8;
  display: grid;
  place-items: center;
}
.picker-alert {
  margin: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.45rem;
  padding: 0.7rem 0.95rem;
  border-radius: 999px;
  font-size: 0.9rem;
  font-weight: 600;
  line-height: 1.3;
  text-align: center;
}
.picker-alert.is-ok {
  background: #e7f7ee;
  color: #1a7a4c;
  border: 1px solid #c6ead4;
}
.picker-alert.is-danger {
  background: #fdeaee;
  color: var(--danger);
  border: 1px solid #f0a8b6;
}
.picker-alert-icon {
  display: grid;
  place-items: center;
  flex: none;
}
.picker-empty {
  text-align: center;
  display: grid;
  gap: 0.55rem;
  justify-items: center;
  padding: 1.25rem 1rem;
  border-radius: 1.1rem;
  background: #fff;
  border: 1px solid rgba(190, 205, 224, 0.65);
  box-shadow: 0 14px 30px -22px rgba(17, 40, 82, 0.4);
}
.picker-empty .hint { margin: 0; }
.exam-list {
  list-style: none;
  padding: 0;
  margin: 0.15rem 0 0;
  display: grid;
  gap: 0.75rem;
}
.exam-pick {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto auto;
  gap: 0.75rem 0.85rem;
  align-items: center;
  padding: 0.85rem 0.9rem;
  border: 1px solid rgba(190, 205, 224, 0.7);
  border-radius: 1.1rem;
  background: #fff;
  box-shadow: 0 14px 30px -22px rgba(17, 40, 82, 0.42);
  transition: border-color 160ms ease, box-shadow 160ms ease, transform 160ms ease;
}
.exam-pick:hover {
  border-color: rgba(10, 107, 255, 0.28);
  box-shadow: 0 18px 34px -20px rgba(17, 40, 82, 0.5);
}
.exam-pick-icon {
  width: 2.7rem;
  height: 2.7rem;
  border-radius: 0.85rem;
  display: grid;
  place-items: center;
  flex: none;
}
.exam-pick-icon.tone-book {
  background: #eef3fa;
  color: #3d5f8f;
}
.exam-pick-icon.tone-cap {
  background: #eaf2ff;
  color: #1f6fff;
}
.exam-pick-body {
  min-width: 0;
  display: grid;
  gap: 0.12rem;
}
.exam-pick-body h2 {
  margin: 0;
  font-size: 1rem;
  letter-spacing: -0.015em;
  line-height: 1.3;
  color: #152a4d;
  font-weight: 700;
}
.exam-pick-meta {
  margin: 0;
  color: #8494ab;
  font-size: 0.8rem;
  font-variant-numeric: tabular-nums;
}
.exam-meta-sep { margin: 0 0.28rem; color: #b0bac9; }
.exam-status {
  display: inline-flex;
  align-items: center;
  gap: 0.28rem;
  padding: 0.28rem 0.6rem;
  border-radius: 999px;
  font-size: 0.74rem;
  font-weight: 700;
  letter-spacing: 0.01em;
  border: 1px solid transparent;
  white-space: nowrap;
}
.exam-status.tone-ok {
  background: #e7f7ee;
  color: #1a7a4c;
  border-color: #c6ead4;
}
.exam-status.tone-neutral {
  background: #eef3f9;
  color: var(--muted);
  border-color: var(--line);
}
.exam-status.tone-done {
  background: #e8f5ef;
  color: #0f7a4f;
  border-color: #b7e0c9;
}
.exam-status.tone-muted {
  background: #f3f4f6;
  color: var(--faint);
  border-color: #e5e7eb;
}
.exam-continue {
  display: inline-flex;
  align-items: center;
  gap: 0.2rem;
  min-height: 2.2rem;
  padding: 0.4rem 0.7rem 0.4rem 0.8rem;
  border-radius: 0.65rem;
  font-size: 0.86rem;
}
.exam-continue svg {
  margin-right: -0.1rem;
  transition: transform 160ms ease;
}
.exam-continue:hover:not(:disabled) svg {
  transform: translateX(2px);
}
.picker-signout {
  justify-self: center;
  margin-top: 0.35rem;
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  min-height: 2.15rem;
  padding: 0.4rem 0.8rem;
  border-radius: 0.65rem;
  border: 1px solid #d5deea;
  background: #fff;
  color: #425970;
  font: inherit;
  font-weight: 650;
  font-size: 0.84rem;
  cursor: pointer;
  box-shadow: 0 8px 18px -16px rgba(17, 40, 82, 0.35);
  transition:
    background 160ms ease,
    border-color 160ms ease,
    color 160ms ease,
    box-shadow 160ms ease,
    transform 140ms ease;
}
.picker-signout:hover {
  background: #f4f8fd;
  border-color: #b7c7dc;
  color: #152a4d;
  box-shadow: 0 12px 22px -16px rgba(17, 40, 82, 0.45);
}
.picker-signout:active {
  transform: translateY(1px);
  background: #eef3f9;
}
.picker-signout:focus-visible {
  outline: 2px solid color-mix(in srgb, var(--azure) 45%, white);
  outline-offset: 2px;
}
.faint { color: var(--faint); font-size: 0.82rem; }

@media (max-width: 640px) {
  .exam-pick {
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-areas:
      "icon body"
      "status status"
      "action action";
  }
  .exam-pick-icon { grid-area: icon; }
  .exam-pick-body { grid-area: body; }
  .exam-status { grid-area: status; justify-self: start; }
  .exam-continue { grid-area: action; width: 100%; justify-content: center; }
}
.empty { padding: 1rem; color: var(--muted); border: 1px dashed var(--line); border-radius: 10px; }
.empty.pad { margin: 1.25rem; }

/* Instructions full page */
.instructions-page {
  position: relative;
  min-height: 100vh;
  min-height: 100dvh;
  display: flex;
  flex-direction: column;
  overflow: auto;
  background: #d7e8f8;
  padding-left: env(safe-area-inset-left, 0px);
  padding-right: env(safe-area-inset-right, 0px);
  padding-bottom: env(safe-area-inset-bottom, 0px);
}
.instructions-backdrop {
  position: absolute;
  inset: 0;
  pointer-events: none;
  overflow: hidden;
}
.instructions-bg-image {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center;
  display: block;
}
.instructions-hero,
.instructions-panel,
.instructions-error {
  position: relative;
  z-index: 1;
}
.instructions-panel {
  width: min(100% - 2rem, 56rem);
  margin: 0.55rem auto 0.9rem;
  display: grid;
  gap: 0.55rem;
}
.instructions-hero {
  --hero-top: clamp(1rem, 3.5vh, 2.5rem);
  width: min(100% - 2rem, 56rem);
  margin: 0 auto;
  padding: max(var(--hero-top), env(safe-area-inset-top, 0px)) 0 0.35rem;
  color: #123157;
  text-align: left;
  background: transparent;
  display: grid;
  gap: 0.55rem;
}
.instructions-identity {
  display: grid;
  justify-items: center;
  gap: 0.45rem;
  text-align: center;
}
.instructions-brand {
  width: 2.55rem;
  height: 2.55rem;
  margin: 0;
  border-radius: 0.8rem;
  display: grid;
  place-items: center;
  background: #fff;
  color: #1f6fff;
  box-shadow:
    0 1px 0 rgba(255, 255, 255, 0.9) inset,
    0 10px 24px -14px rgba(20, 48, 96, 0.45);
}
.instructions-brand svg {
  width: 1.35rem;
  height: 1.35rem;
}
.instructions-identity-text {
  min-width: 0;
  max-width: min(100%, 40rem);
  text-align: center;
}
.instructions-centre {
  margin: 0;
  text-transform: none;
  letter-spacing: -0.015em;
  font-size: 0.98rem;
  font-weight: 750;
  color: #123157;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 100%;
  line-height: 1.2;
}
.instructions-hero h1 {
  margin: 0.12rem 0 0;
  max-width: 100%;
  font-size: 0.9rem;
  letter-spacing: -0.01em;
  line-height: 1.25;
  color: #5d7391;
  font-weight: 600;
}
.instructions-candidate {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  gap: 0.7rem 0.85rem;
  align-items: center;
  padding: 0.55rem 0.7rem;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.96);
  border: 1px solid rgba(255, 255, 255, 0.75);
  box-shadow: 0 12px 28px -22px rgba(20, 49, 90, 0.45);
}
.instructions-candidate-avatar {
  width: 2.55rem;
  height: 2.55rem;
  border-radius: 999px;
  display: grid;
  place-items: center;
  background: linear-gradient(180deg, #2f7dff 0%, #1a63ef 100%);
  color: #fff;
  font-weight: 750;
  font-size: 0.85rem;
  overflow: hidden;
  box-shadow: 0 10px 20px -14px rgba(10, 70, 180, 0.85);
}
.instructions-candidate-avatar img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.instructions-candidate-text {
  display: grid;
  gap: 0.05rem;
  min-width: 0;
}
.instructions-candidate-label {
  font-size: 0.66rem;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: #6b7c95;
  font-weight: 700;
}
.instructions-candidate-text strong {
  font-size: 1rem;
  line-height: 1.2;
  color: #123157;
  overflow-wrap: anywhere;
}
.instructions-candidate-text .mono {
  color: #5d7391;
  font-size: 0.8rem;
}
.instructions-meta {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 0.3rem 0.65rem;
}
.instructions-meta li {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  padding: 0.28rem 0.5rem;
  border-radius: 999px;
  background: #eef4ff;
  border: 1px solid #d7e6f8;
  color: #23406a;
  font-size: 0.74rem;
  font-weight: 600;
}
.instructions-meta li svg {
  color: #1a73ff;
}
.instructions-meta .mono {
  font-size: 0.74rem;
}
@media (max-width: 720px) {
  .instructions-candidate {
    grid-template-columns: auto minmax(0, 1fr);
  }
  .instructions-meta {
    grid-column: 1 / -1;
    justify-content: flex-start;
  }
}
.instructions-error {
  margin: 0.85rem 1.5rem 0;
}
.instructions-card {
  width: 100%;
  margin: 0;
  padding: 0.85rem 1rem 0.75rem;
  border-radius: 1.1rem;
  background: rgba(255, 255, 255, 0.97);
  border: 1px solid rgba(255, 255, 255, 0.75);
  box-shadow: 0 22px 48px -28px rgba(20, 49, 90, 0.5);
}
.instructions-card-head {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 0.55rem;
  align-items: start;
  margin-bottom: 0.55rem;
}
.instructions-card-icon {
  width: 2rem;
  height: 2rem;
  border-radius: 0.65rem;
  display: grid;
  place-items: center;
  background: #e8f1ff;
  color: #1a73ff;
}
.instructions-card-head h2 {
  margin: 0 0 0.1rem;
  font-size: 1.05rem;
  color: #123157;
  letter-spacing: -0.02em;
}
.instructions-card-head p {
  margin: 0;
  color: #6b7c95;
  font-size: 0.8rem;
  line-height: 1.3;
}
.instructions-grid {
  display: grid;
  grid-template-columns: minmax(0, 0.75fr) minmax(0, 1.25fr);
  gap: 0.55rem 0.9rem;
  align-items: center;
}
.instructions-art {
  display: grid;
  place-items: center;
  min-height: 0;
  padding: 0.15rem;
}
.instructions-art-svg {
  width: min(100%, 12.5rem);
  height: auto;
}
.instructions-list {
  list-style: none;
  margin: 0;
  padding: 0;
  border-left: 1px solid #e3ebf5;
  padding-left: 0.7rem;
}
.instructions-list li {
  display: grid;
  grid-template-columns: auto auto minmax(0, 1fr);
  gap: 0.45rem;
  align-items: center;
  padding: 0.35rem 0;
  border-bottom: 1px solid #eaf0f7;
}
.instructions-list li:last-child {
  border-bottom: 0;
}
.instructions-num {
  width: 1.4rem;
  height: 1.4rem;
  border-radius: 999px;
  display: grid;
  place-items: center;
  background: #e8f1ff;
  color: #1a73ff;
  font-size: 0.7rem;
  font-weight: 700;
}
.instructions-step-icon {
  color: #23406a;
  display: grid;
  place-items: center;
}
.instructions-step-icon svg {
  width: 15px;
  height: 15px;
}
.instructions-step-text {
  color: #23406a;
  font-size: 0.84rem;
  line-height: 1.3;
  font-weight: 500;
}
.instructions-step-text :deep(strong) {
  font-weight: 700;
  color: #123157;
}
.instructions-guide {
  margin-top: 0.65rem;
  padding-top: 0.6rem;
  border-top: 1px solid #e6eef7;
}
.instructions-guide h3 {
  margin: 0 0 0.45rem;
  font-size: 0.88rem;
  color: #123157;
  letter-spacing: -0.015em;
}
.instructions-guide-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.45rem;
}
.instructions-guide-card {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 0.45rem;
  align-items: start;
  padding: 0.55rem 0.6rem;
  border-radius: 12px;
  background: #f7faff;
  border: 1px solid #e3ebf5;
}
.instructions-guide-icon {
  width: 1.75rem;
  height: 1.75rem;
  border-radius: 0.55rem;
  display: grid;
  place-items: center;
  background: #e8f1ff;
  color: #1a73ff;
}
.instructions-guide-icon svg {
  width: 14px;
  height: 14px;
}
.instructions-guide-card.tone-timer .instructions-guide-icon {
  background: #eaf7f1;
  color: #0f7a4f;
}
.instructions-guide-card.tone-submit .instructions-guide-icon {
  background: #fdeaee;
  color: #b4233c;
}
.instructions-guide-card h4 {
  margin: 0 0 0.1rem;
  font-size: 0.78rem;
  color: #123157;
}
.instructions-guide-card p {
  margin: 0;
  color: #5d7391;
  font-size: 0.72rem;
  line-height: 1.3;
}
.instructions-guide-card p :deep(strong) {
  color: #123157;
  font-weight: 700;
}
.instructions-shortcut-keys {
  list-style: none;
  margin: 0.5rem 0 0;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.3rem 0.55rem;
}
.instructions-shortcut-keys li {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  color: #5d7391;
  font-size: 0.72rem;
  font-weight: 600;
}
.instructions-shortcut-keys kbd,
.instructions-shortcut-keys .chip {
  display: inline-grid;
  place-items: center;
  min-width: 1.35rem;
  min-height: 1.25rem;
  padding: 0 0.28rem;
  border-radius: 6px;
  border: 1px solid #d5deea;
  background: #fff;
  color: #123157;
  font: inherit;
  font-size: 0.68rem;
  font-weight: 700;
  box-shadow: 0 1px 0 rgba(18, 49, 87, 0.06);
}
.instructions-shortcut-keys .chip {
  min-width: 0;
  padding: 0.1rem 0.4rem;
  background: #fdeaee;
  border-color: #f0a8b6;
  color: #b4233c;
}
.instructions-footer {
  display: flex;
  justify-content: center;
  flex-wrap: wrap;
  gap: 0.55rem;
  padding: 0;
  margin: 0;
}
.instructions-back {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  background: #fff;
  color: #1a73ff;
  border: 1.5px solid #9ec2f5;
  box-shadow: 0 8px 16px -14px rgba(17, 40, 82, 0.35);
}
.instructions-back:hover:not(:disabled) {
  background: #f4f8ff;
  border-color: #7eb0ff;
}
.instructions-back,
.instructions-start {
  min-height: 2.2rem;
  font-size: 0.86rem;
}
.instructions-start {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  padding-inline: 0.9rem;
  border-radius: 0.65rem;
  background: linear-gradient(180deg, #3b8dff 0%, #0a6bff 60%, #0860ea 100%);
}
@media (max-width: 860px) {
  .instructions-grid {
    grid-template-columns: 1fr;
  }
  .instructions-list {
    border-left: 0;
    padding-left: 0;
  }
  .instructions-art {
    display: none;
  }
  .instructions-centre {
    white-space: normal;
  }
  .instructions-guide-grid {
    grid-template-columns: 1fr;
  }
}

/* Exam layout */
.exam-layout {
  position: relative;
  height: 100vh;
  height: 100dvh;
  max-height: 100vh;
  max-height: 100dvh;
  overflow: hidden;
  display: grid;
  grid-template-columns: minmax(22.5rem, 24.5rem) minmax(0, 1fr);
}
.exam-layout.is-frozen .sidebar,
.exam-layout.is-frozen .exam-main {
  filter: grayscale(0.15) brightness(0.92);
  pointer-events: none;
  user-select: none;
}
.centre-freeze {
  position: absolute;
  inset: 0;
  z-index: 40;
  display: grid;
  place-items: center;
  padding: 1.5rem;
  background: rgba(12, 28, 52, 0.55);
}
.centre-freeze-card {
  width: min(100%, 28rem);
  background: #fff;
  border-radius: 18px;
  padding: 1.5rem 1.45rem 1.35rem;
  text-align: center;
  box-shadow:
    0 1px 0 rgba(255, 255, 255, 0.85) inset,
    0 24px 48px -24px rgba(11, 30, 75, 0.55);
}
.centre-freeze-icon {
  width: 3.1rem;
  height: 3.1rem;
  margin: 0 auto 0.85rem;
  border-radius: 999px;
  display: grid;
  place-items: center;
  color: #b4233c;
  background: #fdeaee;
}
.centre-freeze-card h2 {
  margin: 0 0 0.45rem;
  font-size: 1.25rem;
  letter-spacing: -0.02em;
  color: #123157;
}
.centre-freeze-card p {
  margin: 0;
  color: #5d7391;
  font-size: 0.92rem;
  line-height: 1.45;
}
.centre-freeze-meta {
  margin-top: 0.85rem !important;
  font-size: 0.78rem !important;
  color: #7a8da8 !important;
  overflow-wrap: anywhere;
}
.centre-freeze-timer {
  margin-top: 0.85rem !important;
  color: #123157 !important;
  font-size: 0.98rem !important;
}
.centre-freeze-timer strong {
  font-variant-numeric: tabular-nums;
  font-weight: 750;
}
.centre-freeze-timer span {
  margin-left: 0.35rem;
  color: #b4233c;
  font-weight: 650;
  font-size: 0.82rem;
}
.submit-confirm {
  position: fixed;
  inset: 0;
  z-index: 60;
  display: grid;
  place-items: center;
  padding: 1.25rem;
  background: rgba(7, 24, 51, 0.62);
}
.submit-confirm-card {
  width: min(26rem, 100%);
  padding: 1.35rem 1.4rem 1.2rem;
  border-radius: 1rem;
  background: #fff;
  border: 1px solid var(--line);
  box-shadow: 0 24px 48px -28px rgba(7, 24, 51, 0.55);
}
.submit-confirm-card h2 {
  margin: 0 0 0.45rem;
  font-size: 1.15rem;
  font-weight: 650;
  color: var(--ink);
}
.submit-confirm-card p {
  margin: 0 0 1.1rem;
  color: var(--muted);
  font-size: 0.92rem;
  line-height: 1.45;
}
.submit-confirm-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 0.55rem;
}
.app-alert-modal {
  position: fixed;
  inset: 0;
  z-index: 70;
  display: grid;
  place-items: center;
  padding: 1.25rem;
  background: rgba(7, 24, 51, 0.62);
}
.app-alert-card {
  width: min(24rem, 100%);
  padding: 1.35rem 1.4rem 1.2rem;
  border-radius: 1rem;
  background: #fff;
  border: 1px solid var(--line);
  box-shadow: 0 24px 48px -28px rgba(7, 24, 51, 0.55);
  text-align: left;
}
.app-alert-card h2 {
  margin: 0 0 0.45rem;
  font-size: 1.15rem;
  font-weight: 650;
}
.app-alert-card.is-danger h2 {
  color: var(--danger);
}
.app-alert-card.is-ok h2 {
  color: var(--ok);
}
.app-alert-card.is-busy h2 {
  color: var(--azure);
}
.app-alert-card p {
  margin: 0;
  color: var(--muted);
  font-size: 0.92rem;
  line-height: 1.45;
  white-space: pre-wrap;
  word-break: break-word;
}
.app-alert-card:not(.is-busy) p {
  margin-bottom: 1.1rem;
}
.app-alert-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 0.55rem;
}
.centre-freeze-hint {
  margin-top: 0.7rem !important;
  font-size: 0.82rem !important;
  font-weight: 600;
  color: #1a73ff !important;
}
.sidebar {
  background: #ffffff;
  color: #123157;
  padding: 1.15rem 1rem 1.05rem;
  display: flex;
  flex-direction: column;
  gap: 0.85rem;
  height: 100%;
  max-height: 100%;
  min-height: 0;
  overflow: hidden;
  min-width: 0;
  border-right: 1px solid #d7e2ef;
  z-index: 1;
  box-shadow: 8px 0 28px -24px rgba(18, 49, 87, 0.35);
}
.sidebar-top {
  display: grid;
  gap: 0.85rem;
  min-width: 0;
  flex: 0 0 auto;
}
.profile { display: flex; gap: 0.75rem; align-items: center; min-width: 0; }
.profile-card {
  flex-direction: row;
  align-items: center;
  text-align: left;
  gap: 0.75rem;
  padding: 0.7rem 0.8rem;
  border-radius: 14px;
  background: #f3f6fb;
  border: 1px solid #e4ebf4;
}
.photo {
  position: relative;
  width: 3.15rem;
  height: 3.15rem;
  border-radius: 0.85rem;
  background: linear-gradient(180deg, #2f7dff 0%, #1a63ef 100%);
  border: 0;
  color: #fff;
  display: grid;
  place-items: center;
  font-weight: 750;
  font-size: 0.95rem;
  overflow: visible;
  flex: 0 0 auto;
  box-shadow: 0 12px 24px -14px rgba(10, 70, 180, 0.85);
}
.photo img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  border-radius: inherit;
}
.photo-status {
  position: absolute;
  right: -0.05rem;
  bottom: -0.05rem;
  width: 0.78rem;
  height: 0.78rem;
  border-radius: 999px;
  background: #22c55e;
  border: 2px solid #fff;
  box-shadow: 0 2px 6px -2px rgba(15, 122, 79, 0.55);
}
.profile-text {
  display: grid;
  gap: 0.12rem;
  min-width: 0;
  justify-items: start;
  flex: 1 1 auto;
}
.profile-text strong {
  font-size: 0.95rem;
  line-height: 1.25;
  overflow-wrap: anywhere;
  letter-spacing: -0.015em;
  font-weight: 750;
  color: #123157;
}
.profile-text .mono {
  color: #6b7c95;
  font-size: 0.78rem;
}
.details {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(4.6rem, 1fr));
  gap: 0.45rem;
}
.details-card {
  padding: 0.65rem 0.7rem;
  border-radius: 14px;
  background: #f3f6fb;
  border: 1px solid #e4ebf4;
}
.details li {
  display: grid;
  grid-template-columns: 1fr;
  gap: 0.15rem;
  align-items: start;
  min-width: 0;
  color: #5d7391;
  padding: 0.15rem 0.2rem;
}
.detail-icon {
  display: none;
}
.details li > span:not(.detail-icon) {
  display: grid;
  gap: 0.08rem;
  min-width: 0;
}
.details em {
  font-style: normal;
  font-size: 0.68rem;
  text-transform: none;
  letter-spacing: 0;
  color: #7a8da8;
  font-weight: 500;
}
.details strong {
  font-size: 0.86rem;
  color: #123157;
  line-height: 1.2;
  overflow-wrap: anywhere;
  font-weight: 700;
}
.detail-code { font-weight: 700; letter-spacing: 0.01em; }
.detail-extra {
  margin-left: 0.3rem;
  color: #6b7c95;
  font-size: 0.76rem;
  font-weight: 600;
}
.q-nav {
  display: flex;
  flex-direction: column;
  gap: 0.55rem;
  padding-top: 0.15rem;
  border-top: 0;
  flex: 1 1 auto;
  min-height: 0;
  overflow: hidden;
}
.q-nav-head,
.q-progress,
.q-legend,
.save-status,
.q-nav > .faint {
  flex: 0 0 auto;
}
.cam-strip {
  display: grid;
  gap: 0.35rem;
  margin-top: auto;
  padding-top: 0.65rem;
  border-top: 1px solid #d7e2ef;
  flex: 0 0 auto;
}
.cam-strip-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.45rem;
  font-size: 0.78rem;
  color: #123157;
}
.cam-strip-head strong {
  font-weight: 700;
  letter-spacing: 0.01em;
}
.cam-chip {
  font-size: 0.68rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  padding: 0.18rem 0.45rem;
  border-radius: 999px;
  border: 1px solid transparent;
}
.cam-chip.live {
  color: #0d6b45;
  background: #e5f7ee;
  border-color: #b7e6cb;
}
.cam-chip.busy {
  color: #8a5a12;
  background: #fff4df;
  border-color: #f0d7a2;
}
.cam-chip.off {
  color: #6b7c95;
  background: #eef2f7;
  border-color: #d7e0eb;
}
.cam-frame {
  position: relative;
  width: 100%;
  aspect-ratio: 4 / 3;
  max-height: min(132px, 18vh);
  border-radius: 10px;
  overflow: hidden;
  background: #0b1c33;
  border: 1px solid #1a3358;
}
.cam-video {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
  transform: scaleX(-1);
}
.cam-video.is-hidden {
  position: absolute;
  opacity: 0;
  pointer-events: none;
}
.cam-placeholder {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
  color: #9db0c9;
  font-size: 0.78rem;
  font-weight: 600;
  background: linear-gradient(160deg, #10243f, #0b1c33);
}
.cam-hint {
  margin: 0;
  font-size: 0.72rem;
  line-height: 1.35;
  color: #6b7c95;
}
.q-nav-head {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 0.5rem;
  font-size: 0.8rem;
  font-weight: 700;
}
.q-nav-title {
  color: #123157;
  font-size: 0.9rem;
  font-weight: 700;
}
.q-nav-count {
  font-variant-numeric: tabular-nums;
  color: #6b7c95;
  font-weight: 550;
  font-size: 0.78rem;
}
.q-progress {
  height: 0.28rem;
  border-radius: 999px;
  background: #e4ebf4;
  overflow: hidden;
}
.q-progress-fill {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: linear-gradient(90deg, #14915f, #2ecf8a);
  transition: width 220ms cubic-bezier(0.16, 1, 0.3, 1);
}
.pad-sm { padding: 0.35rem 0; }
.q-grid {
  display: grid;
  grid-template-columns: repeat(10, minmax(0, 1fr));
  gap: 0.32rem;
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
  padding: 0.1rem;
  scrollbar-width: thin;
  scrollbar-color: #b7c6d8 transparent;
  align-content: start;
}
.q-chip {
  border: 1px solid #d5deea;
  background: #f4f7fb;
  color: #23406a;
  border-radius: 7px;
  padding: 0;
  min-height: 1.95rem;
  aspect-ratio: 1 / 1;
  display: inline-grid;
  place-items: center;
  font: inherit;
  font-weight: 700;
  font-size: 0.72rem;
  font-variant-numeric: tabular-nums;
  line-height: 1;
  cursor: pointer;
  transition: background 160ms ease, border-color 160ms ease, color 160ms ease, transform 160ms ease;
}
@media (hover: hover) and (pointer: fine) {
  .q-chip:hover { background: #e8eef6; border-color: #c5d2e3; }
}
.q-chip:active { transform: translateY(1px); }
.q-chip:focus-visible {
  outline: 2px solid #7eb6ff;
  outline-offset: 2px;
}
.q-chip.answered { background: #14915f; border-color: #14915f; color: #fff; }
.q-chip.review {
  background: #f3b23a;
  border-color: #e09a12;
  color: #3d2a05;
}
.q-chip.current {
  background: #1a73ff;
  border-color: #1a73ff;
  color: #fff;
  box-shadow: 0 0 0 2px rgba(26, 115, 255, 0.22);
}
.save-status {
  margin: 0.15rem 0 0;
  min-height: 1rem;
  font-size: 0.72rem;
  color: #6b7c95;
  font-weight: 550;
}
.q-legend {
  list-style: none;
  margin: 0.15rem 0 0;
  padding: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem 0.85rem;
  color: #6b7c95;
  font-size: 0.72rem;
}
.q-legend li { display: inline-flex; align-items: center; gap: 0.35rem; }
.q-legend .swatch {
  width: 0.7rem;
  height: 0.7rem;
  border-radius: 3px;
  background: #f4f7fb;
  border: 1px solid #d5deea;
  display: inline-block;
}
.q-legend .swatch.current {
  border-radius: 999px;
  background: #1a73ff;
  border-color: #1a73ff;
}
.q-legend .swatch.answered {
  background: #14915f;
  border-color: #14915f;
}
.q-legend .swatch.review {
  background: #f3b23a;
  border-color: #e09a12;
}
.q-legend .swatch.open {
  background: #f4f7fb;
  border-color: #d5deea;
}
.exam-main-actions {
  display: inline-flex;
  align-items: center;
  gap: 0.55rem;
  flex: none;
  margin-left: auto;
}
.submit-exam {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.35rem;
  border-radius: 999px;
  min-height: 2.25rem;
  padding: 0.4rem 0.9rem;
  font-size: 0.84rem;
  white-space: nowrap;
}

.exam-main {
  position: relative;
  display: grid;
  grid-template-rows: auto minmax(0, 1fr) auto;
  min-width: 0;
  height: 100%;
  min-height: 0;
  background: #eaf3fb;
  overflow: hidden;
}
.exam-backdrop {
  position: absolute;
  inset: 0;
  pointer-events: none;
  overflow: hidden;
  z-index: 0;
}
.exam-bg-image {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center top;
  display: block;
  opacity: 0.72;
}
.exam-main-bar,
.exam-stage,
.exam-nav {
  position: relative;
  z-index: 1;
}
.exam-main-bar {
  padding:
    max(0.85rem, env(safe-area-inset-top, 0px))
    max(1.35rem, env(safe-area-inset-right, 0px))
    0.85rem
    max(1.35rem, env(safe-area-inset-left, 0px));
  background: rgba(255, 255, 255, 0.97);
  display: flex;
  align-items: center;
  gap: 0.75rem;
  min-width: 0;
  border-bottom: 1px solid rgba(213, 222, 234, 0.55);
}
.exam-main-brand {
  width: 2.55rem;
  height: 2.55rem;
  border-radius: 0.8rem;
  display: grid;
  place-items: center;
  flex: none;
  background: linear-gradient(180deg, #4d9aff 0%, #1a73ff 100%);
  color: #fff;
  box-shadow: 0 10px 22px -12px rgba(10, 70, 180, 0.7);
}
.exam-main-divider {
  width: 1px;
  height: 2.1rem;
  background: #d7e2ef;
  flex: none;
}
.exam-main-title { min-width: 0; flex: 1 1 auto; }
.exam-main-bar h2 {
  margin: 0;
  font-size: 1.12rem;
  letter-spacing: -0.02em;
  line-height: 1.2;
  font-weight: 750;
  color: #123157;
}
.exam-main-meta {
  margin: 0.14rem 0 0;
  color: #6b7c95;
  font-size: 0.86rem;
  line-height: 1.3;
  overflow-wrap: anywhere;
}
.timer-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.55rem 0.9rem;
  border-radius: 999px;
  border: 1px solid #d5e6f8;
  background: #eaf3fc;
  color: #123157;
  flex: none;
  margin-left: 0;
  box-shadow: none;
}
.timer-pill svg { color: #1a73ff; flex: none; }
.timer-pill strong {
  font-variant-numeric: tabular-nums;
  font-size: 1.12rem;
  letter-spacing: 0.01em;
  line-height: 1;
  font-weight: 750;
}
.timer-pill-label {
  font-size: 0.86rem;
  letter-spacing: 0;
  text-transform: none;
  color: #5d7391;
  font-weight: 600;
}
.timer-pill.critical {
  background: #fdeaee;
  border-color: #f0a8b6;
  color: var(--danger);
}
.timer-pill.critical svg,
.timer-pill.critical .timer-pill-label {
  color: color-mix(in srgb, var(--danger) 75%, #6b1a28);
}
.timer-pill.urgent {
  box-shadow: 0 0 0 1px color-mix(in srgb, var(--danger) 35%, transparent);
}
.timer-blink {
  animation: timer-text-blink 0.85s ease-in-out infinite;
}
@keyframes timer-text-blink {
  0%,
  100% { opacity: 1; }
  50% { opacity: 0.28; }
}
@media (prefers-reduced-motion: reduce) {
  .timer-blink { animation: none; }
}

.exam-stage {
  min-width: 0;
  min-height: 0;
  overflow: auto;
  padding: 1rem 1.5rem;
  display: grid;
  align-content: safe center;
  justify-items: center;
  gap: 0.65rem;
}
.exam-banner {
  margin: 0;
  max-width: 46rem;
  width: 100%;
  justify-self: center;
}
.question-card {
  width: 100%;
  max-width: 46rem;
  margin: 0 auto;
  padding: 1rem 1.15rem 1.05rem;
  background: #fff;
  border: 0;
  border-radius: 16px;
  box-shadow:
    0 1px 0 rgba(255, 255, 255, 0.9) inset,
    0 22px 48px -30px rgba(11, 30, 75, 0.42);
  animation: question-in 140ms cubic-bezier(0.16, 1, 0.3, 1) both;
}
@keyframes question-in {
  from {
    opacity: 0;
    transform: translateY(6px);
  }
  to {
    opacity: 1;
    transform: none;
  }
}
@media (prefers-reduced-motion: reduce) {
  .question-card { animation: none; }
  .q-progress-fill,
  .nav-progress-bar span { transition: none; }
}
.question-card-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.4rem 0.85rem;
  margin-bottom: 0.6rem;
}
.question-badge {
  display: inline-flex;
  align-items: center;
  padding: 0.28rem 0.7rem;
  border-radius: 999px;
  background: #e8f1ff;
  color: #1a63ef;
  font-size: 0.74rem;
  font-weight: 700;
  letter-spacing: 0.01em;
}
.question-section {
  display: inline-flex;
  align-items: center;
  padding: 0.22rem 0.55rem;
  border-radius: 999px;
  background: #eef2f7;
  color: #3d5270;
  font-size: 0.72rem;
  font-weight: 650;
}
.question-type {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  color: #6b7c95;
  font-size: 0.78rem;
  font-weight: 600;
}
.question-type svg { color: #8fa3bd; }
.mark-review {
  margin-left: auto;
  border: 1px solid #d5deea;
  background: #fff;
  color: #3d5270;
  border-radius: 999px;
  padding: 0.28rem 0.75rem;
  font: inherit;
  font-size: 0.74rem;
  font-weight: 650;
  cursor: pointer;
}
.mark-review:hover { border-color: #c5d2e3; background: #f7fafc; }
.mark-review.on {
  background: #fff6e5;
  border-color: #e09a12;
  color: #8a5a12;
}
.stem {
  line-height: 1.4;
  font-size: 1.08rem;
  font-weight: 700;
  letter-spacing: -0.02em;
  margin: 0 0 0.75rem;
  color: #123157;
  max-width: none;
  width: 100%;
}
.stem :deep(p) { margin: 0 0 0.4rem; }
.stem :deep(p:last-child) { margin-bottom: 0; }
.opts {
  display: grid;
  gap: 0.4rem;
  width: 100%;
  max-width: none;
}
.opt {
  position: relative;
  display: grid;
  grid-template-columns: auto auto minmax(0, 1fr);
  column-gap: 0.6rem;
  align-items: center;
  width: 100%;
  box-sizing: border-box;
  padding: 0.5rem 0.7rem;
  border: 1.5px solid #d7e2ef;
  border-radius: 11px;
  cursor: pointer;
  font-weight: 500;
  background: #fff;
  transition: border-color 160ms ease, background 160ms ease, box-shadow 160ms ease, transform 160ms ease;
}
.opt input {
  position: absolute;
  inset: 0;
  width: auto;
  height: auto;
  min-width: 0;
  min-height: 0;
  margin: 0;
  padding: 0;
  border: 0;
  opacity: 0;
  cursor: pointer;
  appearance: none;
}
.opt-radio {
  width: 1rem;
  height: 1rem;
  border-radius: 999px;
  border: 1.7px solid #b7c6d8;
  background: #fff;
  box-shadow: inset 0 0 0 2.5px #fff;
  transition: border-color 160ms ease, background 160ms ease, box-shadow 160ms ease;
}
.opt-key {
  display: inline-grid;
  place-items: center;
  min-width: 1.55rem;
  height: 1.55rem;
  border-radius: 999px;
  background: #e8f1ff;
  color: #1a63ef;
  font-weight: 750;
  font-size: 0.78rem;
  font-variant-numeric: tabular-nums;
}
.opt-text {
  align-self: center;
  min-width: 0;
  font-size: 0.92rem;
  line-height: 1.3;
  color: #123157;
  font-weight: 600;
  overflow-wrap: break-word;
}
@media (hover: hover) and (pointer: fine) {
  .opt:hover {
    border-color: color-mix(in srgb, var(--azure) 40%, #d7e2ef);
    background: #f7faff;
  }
}
.opt:active { background: #f3f7fd; }
.opt:focus-within:has(:focus-visible),
.opt:has(input:focus-visible) {
  outline: 2px solid color-mix(in srgb, var(--azure) 45%, white);
  outline-offset: 2px;
}
.opt.is-selected,
.opt:has(input:checked) {
  border-color: #1a73ff;
  background: #eaf3ff;
  box-shadow: 0 12px 26px -18px rgba(10, 107, 255, 0.55);
}
.opt.is-selected:active,
.opt:has(input:checked):active {
  background: #eaf3ff;
}
.opt.is-selected .opt-radio,
.opt input:checked + .opt-radio,
.opt:has(input:checked) .opt-radio {
  border-color: #1a73ff;
  background: #1a73ff;
  box-shadow: inset 0 0 0 3px #fff;
}
.opt.is-selected .opt-key,
.opt input:checked ~ .opt-key,
.opt:has(input:checked) .opt-key {
  background: #1a73ff;
  color: #fff;
}

.exam-nav {
  padding:
    0.75rem
    max(1.35rem, env(safe-area-inset-right, 0px))
    max(1.1rem, env(safe-area-inset-bottom, 0px))
    max(1.35rem, env(safe-area-inset-left, 0px));
  border-top: 0;
  background: transparent;
}
.exam-nav-shell {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  align-items: center;
  gap: 0;
  width: 100%;
  max-width: 54rem;
  margin: 0 auto;
  background: rgba(255, 255, 255, 0.96);
  border: 1px solid rgba(213, 222, 234, 0.9);
  border-radius: 16px;
  box-shadow:
    0 1px 0 rgba(255, 255, 255, 0.9) inset,
    0 16px 36px -24px rgba(11, 30, 75, 0.4);
  overflow: hidden;
}
.exam-nav-section {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 0.7rem 0.95rem;
  min-width: 0;
}
.exam-nav-section + .exam-nav-section {
  border-left: 1px solid #e4ebf4;
}
.exam-nav-mid {
  padding-inline: 1.1rem;
}
.nav-btn {
  min-width: 7.25rem;
  min-height: 2.25rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.35rem;
  border-radius: 10px;
  padding: 0.4rem 0.85rem;
  font-size: 0.86rem;
  box-shadow: none;
}
.nav-btn.secondary {
  color: #1a63ef;
  background: #e8eef8;
}
.nav-btn.primary {
  box-shadow: 0 10px 18px -14px rgba(10, 107, 255, 0.7);
}
.nav-submit {
  min-width: 7.25rem;
}
.btn:focus-visible {
  outline: 2px solid color-mix(in srgb, var(--azure) 50%, white);
  outline-offset: 2px;
}
.nav-progress {
  display: grid;
  justify-items: center;
  gap: 0.35rem;
  text-align: center;
  min-width: 0;
  width: min(100%, 16rem);
  margin: 0 auto;
}
.nav-progress-text {
  margin: 0;
  display: grid;
  gap: 0.06rem;
  font-size: 0.86rem;
  color: #5d7391;
  font-variant-numeric: tabular-nums;
  line-height: 1.25;
}
.nav-progress-text strong {
  color: #123157;
  font-weight: 700;
  font-size: 0.92rem;
}
.nav-progress-bar {
  width: 100%;
  height: 0.32rem;
  border-radius: 999px;
  background: #e4ebf4;
  overflow: hidden;
}
.nav-progress-bar span {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: linear-gradient(90deg, #14915f, #2ecf8a);
  transition: width 220ms cubic-bezier(0.16, 1, 0.3, 1);
}
.nav-complete { color: var(--ok); font-weight: 650; }

@media (max-width: 1180px) {
  .exam-layout {
    grid-template-columns: minmax(16.5rem, 19rem) minmax(0, 1fr);
  }
}

@media (max-width: 860px) {
  .exam-layout {
    grid-template-columns: 1fr;
    grid-template-rows: minmax(0, 1fr) auto;
    height: 100vh;
    height: 100dvh;
    max-height: 100vh;
    max-height: 100dvh;
    overflow: hidden;
  }
  .exam-main {
    order: -1;
    height: 100%;
    min-height: 0;
    min-width: 0;
    overflow: hidden;
  }
  .sidebar {
    order: 0;
    height: auto;
    max-height: min(38vh, 16.5rem);
    overflow: auto;
    overscroll-behavior: contain;
    border-right: 0;
    border-top: 1px solid #d7e2ef;
    box-shadow: none;
    padding:
      0.55rem
      max(0.75rem, env(safe-area-inset-right, 0px))
      max(0.65rem, env(safe-area-inset-bottom, 0px))
      max(0.75rem, env(safe-area-inset-left, 0px));
    gap: 0.45rem;
  }
  .sidebar-top {
    display: flex;
    align-items: center;
    gap: 0.55rem;
  }
  .details { display: none; }
  .profile { flex: 1 1 auto; }
  .profile-card { padding: 0.4rem 0.55rem; }
  .photo { width: 2.25rem; height: 2.25rem; border-radius: 0.65rem; font-size: 0.75rem; }
  .q-nav { overflow: visible; flex: 0 0 auto; }
  .q-grid {
    display: flex;
    flex: 0 0 auto;
    max-height: none;
    overflow-x: auto;
    overflow-y: hidden;
    overscroll-behavior-x: contain;
    gap: 0.4rem;
    padding-bottom: 0.15rem;
    scroll-padding-inline: 0.2rem;
  }
  .q-chip {
    flex: 0 0 2.4rem;
    width: 2.4rem;
    min-height: 2.4rem;
  }
  .q-legend { display: none; }
  .cam-strip {
    margin-top: 0;
    padding-top: 0.4rem;
  }
  .cam-frame {
    max-height: 84px;
    aspect-ratio: 16 / 9;
  }
  .exam-stage { padding: 0.75rem 0.85rem; align-content: start; min-width: 0; }
  .question-card { padding: 0.9rem 0.85rem 0.95rem; border-radius: 14px; min-width: 0; }
  .stem { font-size: 1rem; margin-bottom: 0.6rem; overflow-wrap: break-word; }
  .exam-main-bar { flex-wrap: wrap; min-width: 0; }
  .exam-main-bar h2,
  .exam-main-meta { overflow-wrap: anywhere; }
  .exam-main-divider { display: none; }
  .exam-main-actions {
    flex: 1 1 100%;
    width: auto;
    max-width: 100%;
    min-width: 0;
    margin-left: 0;
    justify-content: space-between;
  }
  .exam-nav-shell {
    grid-template-columns: 1fr 1fr;
    grid-template-areas:
      "mid mid"
      "prev next";
  }
  .exam-nav-section:first-child { grid-area: prev; border-left: 0; border-top: 1px solid #e4ebf4; }
  .exam-nav-mid { grid-area: mid; border-left: 0; }
  .exam-nav-section:last-child { grid-area: next; border-top: 1px solid #e4ebf4; }
  .nav-btn { width: 100%; min-height: 2.75rem; }
}

@media (max-height: 520px) and (min-width: 700px) {
  .exam-layout {
    grid-template-columns: minmax(13.5rem, 16.5rem) minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    height: 100vh;
    height: 100dvh;
    max-height: 100dvh;
    overflow: hidden;
  }
  .exam-main { order: 0; height: 100%; min-height: 0; }
  .sidebar {
    order: 0;
    height: 100%;
    max-height: none;
    overflow: hidden;
    border-top: 0;
    border-right: 1px solid #d7e2ef;
    padding: 0.55rem 0.65rem;
  }
  .details, .q-legend, .cam-strip { display: none; }
  .q-nav { overflow: hidden; flex: 1 1 auto; }
  .q-grid {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    overflow-x: hidden;
    overflow-y: auto;
    flex: 1 1 auto;
    max-height: none;
  }
  .q-chip { width: auto; flex: initial; min-height: 1.85rem; }
  .exam-main-actions { flex: 0 1 auto; width: auto; }
  .exam-main-divider { display: block; }
  .exam-stage { padding: 0.35rem 0.7rem; }
  .question-card { padding: 0.55rem 0.7rem 0.6rem; }
  .question-card-head { margin-bottom: 0.3rem; }
  .stem { font-size: 0.92rem; margin-bottom: 0.35rem; }
  .opt { padding: 0.32rem 0.55rem; }
  .exam-nav {
    padding-top: 0.35rem;
    padding-bottom: max(0.4rem, env(safe-area-inset-bottom, 0px));
  }
  .exam-nav-shell { grid-template-columns: auto minmax(0, 1fr) auto; grid-template-areas: none; }
  .exam-nav-section:first-child,
  .exam-nav-mid,
  .exam-nav-section:last-child {
    grid-area: auto;
    border-top: 0;
  }
  .exam-nav-section + .exam-nav-section { border-left: 1px solid #e4ebf4; }
  .nav-btn { width: auto; min-height: 2.25rem; }
}

@media (max-width: 520px) {
  .login-card { padding: 1.35rem 1rem 1.15rem; }
  .picker-profile {
    grid-template-columns: auto minmax(0, 1fr) auto;
  }
  .picker-profile-divider { display: none; }
  .timer-pill { padding: 0.45rem 0.7rem; }
  .timer-pill-label { display: none; }
  .submit-exam { min-height: 2.5rem; }
  .sidebar { max-height: 8.75rem; }
  .cam-frame, .cam-hint { display: none; }
  .cam-strip { padding-top: 0.25rem; }
}

@media (pointer: coarse) {
  .opt { min-height: 2.85rem; padding: 0.7rem 0.75rem; }
  .login-input .control,
  .control,
  textarea {
    font-size: 16px;
  }
  .btn, .mark-review { min-height: 2.75rem; }
}
</style>
