<script setup>
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  LayoutDashboard, Building2, Users, GraduationCap, Layers3,
  CalendarDays, Activity, BarChart3, Cloud, Settings, ChevronDown,
  Search, Bell, CircleHelp, Menu, Server, Plus, ArrowUpRight,
  FileText, RefreshCw, Database, ShieldCheck, LogOut, X,
  Sun, Moon, Monitor,
} from 'lucide-vue-next'
import { api } from './api'
import { clearTenantId, syncTenantId } from './tenant'
import { useTheme } from './composables/useTheme'
import LoginView from './components/LoginView.vue'
import PublicLandingView from './components/PublicLandingView.vue'
import PublicRegisterView from './components/PublicRegisterView.vue'
import CollegesView from './components/CollegesView.vue'
import UsersView from './components/UsersView.vue'
import RolesPermissionsView from './components/RolesPermissionsView.vue'
import AcademicView from './components/AcademicView.vue'
import CandidatesView from './components/CandidatesView.vue'
import QuestionsView from './components/QuestionsView.vue'
import QuestionBanksView from './components/QuestionBanksView.vue'
import QuestionTopicsView from './components/QuestionTopicsView.vue'
import ExaminationsView from './components/ExaminationsView.vue'
import ApprovalQueueView from './components/ApprovalQueueView.vue'
import ResultsView from './components/ResultsView.vue'
import AnalyticsView from './components/AnalyticsView.vue'
import ReportsView from './components/ReportsView.vue'
import LiveMonitoringView from './components/LiveMonitoringView.vue'
import GeneralSettingsView from './components/GeneralSettingsView.vue'
import PageHeader from './components/PageHeader.vue'
import PanelCard from './components/PanelCard.vue'
import AcademicBackdrop from './components/AcademicBackdrop.vue'

const { theme, setTheme } = useTheme()
const themeOpen = ref(false)
const themeOptions = [
  { id: 'light', label: 'Light', icon: Sun },
  { id: 'dark', label: 'Dark', icon: Moon },
  { id: 'system', label: 'System', icon: Monitor },
]
const activeTheme = computed(
  () => themeOptions.find((option) => option.id === theme.value) || themeOptions[0],
)

const NAV_SLUGS = {
  Dashboard: 'dashboard',
  Colleges: 'colleges',
  'Examination Centres': 'examination-centres',
  'Centre Servers': 'centre-servers',
  Users: 'users',
  Roles: 'roles',
  Permissions: 'permissions',
  Scope: 'scope',
  Faculties: 'faculties',
  Departments: 'departments',
  Programmes: 'programmes',
  Courses: 'courses',
  Sessions: 'sessions',
  Semesters: 'semesters',
  Levels: 'levels',
  Candidates: 'candidates',
  Questions: 'questions',
  Banks: 'banks',
  Topics: 'topics',
  Exams: 'exams',
  'Approval Queue': 'approval-queue',
  'Live Monitoring': 'live-monitoring',
  Incidents: 'incidents',
  Results: 'results',
  Analytics: 'analytics',
  Reports: 'reports',
  Synchronization: 'synchronization',
  'System Logs': 'system-logs',
  'General Settings': 'general-settings',
  Security: 'security',
  Integrations: 'integrations',
}

const SLUG_TO_NAV = Object.fromEntries(
  Object.entries(NAV_SLUGS).map(([label, slug]) => [slug, label]),
)

const COMING_SOON_NAV = new Set([
  'System Logs',
  'Synchronization',
  'Incidents',
  'Security',
  'Integrations',
])

const currentUser = ref(null)
const bootstrapping = ref(true)
const publicPath = ref(publicPathFromLocation())
const activeNav = ref(navFromLocation())
const openGroup = ref(null)
const mobileMenu = ref(false)
const search = ref('')
const showNotifications = ref(false)
const accountOpen = ref(false)
const session = ref('2025/2026')
const period = ref('This Week')
const scrolled = ref(false)
const topbarRoot = ref(null)

onMounted(async () => {
  window.addEventListener('scroll', onScroll, { passive: true })
  document.addEventListener('pointerdown', onPointerDown)
  window.addEventListener('popstate', onLocationChange)
  // Migrate old hash URLs → clean paths
  if (window.location.hash.startsWith('#/')) {
    const slug = window.location.hash.replace(/^#\/?/, '').split('?')[0].trim() || 'dashboard'
    window.history.replaceState(window.history.state, '', `/${slug}`)
  }
  if (!localStorage.getItem('cbt_token')) {
    // Unauthenticated: keep / , /register, /login — do not force /dashboard.
    if (!isPublicPath(window.location.pathname)) {
      window.history.replaceState({}, '', '/')
      publicPath.value = '/'
    }
    bootstrapping.value = false
    return
  }
  try {
    const me = await api.me()
    currentUser.value = me.data
    await syncTenantId(me.data)
    if (isPublicPath(window.location.pathname)) {
      syncNavToLocation('Dashboard', { replace: true, forceRoot: true })
      publicPath.value = null
    } else {
      syncNavToLocation(activeNav.value, { replace: true })
    }
    await loadLiveDashboardStats()
  } catch {
    localStorage.removeItem('cbt_token')
    clearTenantId()
    if (!isPublicPath(window.location.pathname)) {
      window.history.replaceState({}, '', '/')
      publicPath.value = '/'
    }
  } finally {
    bootstrapping.value = false
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('scroll', onScroll)
  document.removeEventListener('pointerdown', onPointerDown)
  window.removeEventListener('popstate', onLocationChange)
})

function onScroll() {
  scrolled.value = window.scrollY > 8
}

function onPointerDown(event) {
  if (!topbarRoot.value?.contains(event.target)) {
    showNotifications.value = false
    accountOpen.value = false
    themeOpen.value = false
  }
}

async function onAuthenticated(user) {
  currentUser.value = user
  await syncTenantId(user)
  publicPath.value = null
  syncNavToLocation('Dashboard', { replace: true, forceRoot: true })
  await loadLiveDashboardStats()
}

async function loadLiveDashboardStats() {
  if (!currentUser.value) return
  liveStatsLoading.value = true
  const collegeId = localStorage.getItem('cbt_college_id')
  try {
    if (currentUser.value.is_platform_admin) {
      const collegesPayload = await api.colleges({ options: 1 })
      liveTotals.value.colleges = collegesPayload.meta?.total ?? collegesPayload.data?.length ?? null
      const centresPayload = await api.centres({ per_page: 1, page: 1 })
      liveTotals.value.centres = centresPayload.meta?.total ?? null
      if (collegeId) {
        const [candidatesPayload, examsPayload, workflowPayload] = await Promise.all([
          api.candidates(collegeId, { per_page: 1, page: 1 }),
          api.examinations(collegeId, { per_page: 1, page: 1 }),
          api.examinationWorkflow(collegeId).catch(() => null),
        ])
        liveTotals.value.candidates = candidatesPayload.meta?.total ?? null
        liveTotals.value.examinations = examsPayload.meta?.total ?? null
        examWorkflowMode.value = workflowPayload?.data?.mode || 'approval'
      } else {
        liveTotals.value.candidates = null
        liveTotals.value.examinations = null
        examWorkflowMode.value = 'approval'
      }
      recentExams.value = []
      homeCentre.value = null
      return
    }

    if (!collegeId) {
      liveTotals.value = {
        colleges: null,
        centres: null,
        examinations: null,
        candidates: null,
        questions: null,
        registrations: null,
        packages: null,
        queue: null,
      }
      examWorkflowMode.value = 'approval'
      recentExams.value = []
      homeCentre.value = null
      return
    }

    const [
      candidatesPayload,
      examsPayload,
      questionsPayload,
      registrationsPayload,
      packagesPayload,
      centresPayload,
      recentPayload,
      workflowPayload,
    ] = await Promise.all([
      api.candidates(collegeId, { per_page: 1, page: 1 }),
      api.examinations(collegeId, { per_page: 1, page: 1 }),
      api.questions(collegeId, { per_page: 1, page: 1 }),
      api.registrations(collegeId, { per_page: 1, page: 1 }),
      api.examinationPackages(collegeId, { per_page: 1, page: 1 }),
      api.collegeCentres(collegeId),
      api.examinations(collegeId, { per_page: 5, page: 1 }),
      api.examinationWorkflow(collegeId).catch(() => null),
    ])

    examWorkflowMode.value = workflowPayload?.data?.mode || 'approval'
    liveTotals.value.candidates = candidatesPayload.meta?.total ?? null
    liveTotals.value.examinations = examsPayload.meta?.total ?? null
    liveTotals.value.questions = questionsPayload.meta?.total ?? null
    liveTotals.value.registrations = registrationsPayload.meta?.total ?? null
    liveTotals.value.packages = packagesPayload.meta?.total ?? null
    recentExams.value = recentPayload.data || []
    const centres = centresPayload.data || []
    homeCentre.value = centres[0] || null
    liveTotals.value.centres = centres.length

    if (examWorkflowMode.value === 'direct') {
      liveTotals.value.queue = 0
    } else {
      const queuePayload = await api
        .examinationQueue(collegeId, { per_page: 1, page: 1 })
        .catch(() => null)
      liveTotals.value.queue = queuePayload?.meta?.total ?? queuePayload?.data?.length ?? null
    }
  } catch {
    // Keep prior values or dashes on failure
  } finally {
    liveStatsLoading.value = false
  }
}

watch(activeNav, (nav) => {
  if (nav === 'Dashboard' && currentUser.value) loadLiveDashboardStats()
})

async function logout() {
  try { await api.logout() } catch {}
  localStorage.removeItem('cbt_token')
  clearTenantId()
  currentUser.value = null
  navigatePublic('/')
}

const PLATFORM_ONLY_NAV = new Set(['Colleges'])

const navGroups = [
  { label: 'Overview', items: [
    { label: 'Dashboard', icon: LayoutDashboard },
  ]},
  { label: 'Operations', items: [
    { label: 'Institutions', icon: Building2, children: ['Colleges'], platformOnly: true },
    { label: 'Candidates', icon: Users },
    { label: 'Examinations', icon: CalendarDays, children: ['Exams', 'Approval Queue'] },
    { label: 'Question Bank', icon: Layers3, children: ['Questions', 'Banks', 'Topics'] },
    {
      label: 'Academic',
      icon: GraduationCap,
      children: [
        'Faculties',
        'Departments',
        'Programmes',
        'Courses',
        'Sessions',
        'Semesters',
        'Levels',
      ],
    },
    { label: 'Operations', icon: Activity, children: ['Live Monitoring', 'Incidents'] },
    { label: 'Results & Reports', icon: BarChart3, children: ['Results', 'Analytics', 'Reports'] },
    { label: 'Sync & Monitoring', icon: Cloud, children: ['Synchronization', 'System Logs'] },
    { label: 'Users & Access', icon: ShieldCheck, children: ['Users', 'Roles', 'Permissions', 'Scope'] },
    { label: 'System Settings', icon: Settings, children: ['General Settings', 'Security', 'Integrations'] },
  ]},
]

const isPlatformAdmin = computed(() => !!currentUser.value?.is_platform_admin)
const examWorkflowMode = ref('approval')
const isDirectExamWorkflow = computed(() => examWorkflowMode.value === 'direct')

const visibleNavGroups = computed(() =>
  navGroups.map((section) => ({
    ...section,
    items: section.items
      .filter((item) => !item.platformOnly || isPlatformAdmin.value)
      .map((item) => {
        if (!item.children) return item
        return {
          ...item,
          children: item.children.filter(
            (child) => !(child === 'Approval Queue' && isDirectExamWorkflow.value),
          ),
        }
      }),
  })),
)

function isPublicPath(pathname = window.location.pathname) {
  const root = pathname.replace(/^\/+|\/+$/g, '').split('/')[0] || ''
  return root === '' || root === 'register' || root === 'login' || root === 'index.html'
}

function publicPathFromLocation() {
  const root = window.location.pathname.replace(/^\/+|\/+$/g, '').split('/')[0] || ''
  if (root === 'register') return '/register'
  if (root === 'login') return '/login'
  return '/'
}

function navigatePublic(path) {
  const next = path === '/' ? '/' : path
  if (window.location.pathname !== next) {
    window.history.pushState({}, '', next)
  }
  publicPath.value = publicPathFromLocation()
}

function navFromLocation() {
  // Prefer path; fall back to legacy hash during first paint before migration.
  let raw = window.location.pathname.replace(/^\/+|\/+$/g, '')
  if (!raw && window.location.hash.startsWith('#/')) {
    raw = window.location.hash.replace(/^#\/?/, '').split('?')[0].trim()
  }
  // Module root only — keep deep paths like /exams/:id under the same nav item.
  const root = (raw.split('/')[0] || '').trim()
  if (!root || root === 'dashboard' || root === 'index.html') return 'Dashboard'
  // Legacy routes
  if (root === 'categories-subjects') return 'Banks'
  if (root === 'question-repository') return 'Questions'
  if (root === 'faculties-departments') return 'Faculties'
  if (root === 'roles-permissions') return 'Roles'
  if (root === 'examination-list') return 'Exams'
  // Registration now lives on the exam detail Candidates section.
  if (root === 'registration') return 'Exams'
  // Packages are managed from Exams (View package / Mark distributed).
  if (root === 'exam-packages') return 'Exams'
  // Centres / servers live on the college details page now.
  if (root === 'examination-centres' || root === 'centre-servers') return 'Colleges'
  return SLUG_TO_NAV[root] || 'Dashboard'
}

function groupForNav(label) {
  for (const section of visibleNavGroups.value) {
    for (const item of section.items) {
      if (item.label === label) return null
      if (item.children?.includes(label)) return item.label
    }
  }
  return null
}

function canAccessNav(label) {
  if (!PLATFORM_ONLY_NAV.has(label)) return true
  return isPlatformAdmin.value
}

function syncNavToLocation(label, { replace = false, forceRoot = false } = {}) {
  const slug = NAV_SLUGS[label] || 'dashboard'
  const parts = window.location.pathname.replace(/^\/+|\/+$/g, '').split('/').filter(Boolean)
  const currentRoot = parts[0] || 'dashboard'
  // Preserve in-module deep links (e.g. /exams/:id) unless sidebar forces the root.
  if (!forceRoot && currentRoot === slug) return
  const next = `/${slug}`
  const alreadyThere = window.location.pathname === next
  if (!alreadyThere) {
    const url = `${next}${window.location.search}`
    if (replace) window.history.replaceState({ nav: label }, '', url)
    else window.history.pushState({ nav: label }, '', url)
  }
  // pushState does not fire popstate — tell in-module views to re-read the URL.
  if (forceRoot) window.dispatchEvent(new CustomEvent('cbt:navigate'))
}

function onLocationChange() {
  if (!currentUser.value) {
    publicPath.value = publicPathFromLocation()
    return
  }
  if (isPublicPath(window.location.pathname)) {
    syncNavToLocation('Dashboard', { replace: true, forceRoot: true })
    return
  }
  const label = navFromLocation()
  if (label === activeNav.value) return
  activeNav.value = label
  openGroup.value = groupForNav(label)
  mobileMenu.value = false
}

openGroup.value = groupForNav(activeNav.value)

const liveTotals = ref({
  colleges: null,
  centres: null,
  examinations: null,
  candidates: null,
  questions: null,
  registrations: null,
  packages: null,
  queue: null,
})
const recentExams = ref([])
const homeCentre = ref(null)
const liveStatsLoading = ref(false)

const tenantCollege = computed(() => {
  const id = localStorage.getItem('cbt_college_id')
  const memberships = currentUser.value?.colleges || []
  return memberships.find((c) => c.college_id === id || c.id === id) || memberships[0] || null
})

const tenantLabel = computed(
  () =>
    tenantCollege.value?.name ||
    tenantCollege.value?.college_name ||
    tenantCollege.value?.code ||
    'Your college',
)

const collegeBrandMark = computed(() => {
  const raw = String(tenantLabel.value || 'C')
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0]?.toUpperCase() || '')
    .join('')
  return raw || 'C'
})

const productName = computed(() =>
  isPlatformAdmin.value ? 'CBT Central' : tenantLabel.value,
)

const productTagline = computed(() =>
  isPlatformAdmin.value ? 'Admin portal' : 'Examination portal',
)

function fmtCount(n) {
  return n === null || n === undefined ? '—' : Number(n).toLocaleString()
}

function examTone(status) {
  const s = String(status || '').toLowerCase()
  if (['published', 'live', 'ongoing', 'active'].includes(s)) return 'ok'
  if (['approved', 'ready', 'scheduled'].includes(s)) return 'azure'
  if (['draft', 'returned', 'in_review', 'submitted'].includes(s)) return 'warn'
  return 'slate'
}

const stats = computed(() => {
  const tenantNote = localStorage.getItem('cbt_college_id')
    ? 'Current college'
    : 'Select a college'
  return [
    { label: 'Colleges', value: fmtCount(liveTotals.value.colleges), note: 'Platform scope', icon: Building2 },
    { label: 'Centres', value: fmtCount(liveTotals.value.centres), note: 'Registered centres', icon: Server },
    { label: 'Examinations', value: fmtCount(liveTotals.value.examinations), note: tenantNote, icon: CalendarDays },
    { label: 'Candidates', value: fmtCount(liveTotals.value.candidates), note: tenantNote, icon: Users },
    { label: 'Submissions', value: '—', note: 'Coming soon', icon: FileText },
  ]
})

const collegeStats = computed(() => [
  {
    label: 'Candidates',
    value: fmtCount(liveTotals.value.candidates),
    note: 'Active candidates',
    icon: Users,
  },
  {
    label: 'Examinations',
    value: fmtCount(liveTotals.value.examinations),
    note: 'Draft through published',
    icon: CalendarDays,
  },
  {
    label: 'Questions',
    value: fmtCount(liveTotals.value.questions),
    note: 'In the question bank',
    icon: Layers3,
  },
  {
    label: 'Packages',
    value: fmtCount(liveTotals.value.packages),
    note: 'Signed exam packages',
    icon: FileText,
  },
])

const accountRoleLabel = computed(() =>
  isPlatformAdmin.value ? 'Platform administrator' : 'Administrator',
)

const dashboardHeader = computed(() => {
  if (isPlatformAdmin.value) {
    return {
      title: 'System Dashboard',
      description: 'Operations overview for examinations, centres, and platform health.',
    }
  }
  return {
    title: 'Dashboard',
    description: 'Overview of examinations, candidates, and your question bank.',
  }
})

const ACTIVITY_SERIES = {
  'This Week': [
    { day: 'Mon', a: 30, b: 48, c: 70 },
    { day: 'Tue', a: 36, b: 53, c: 80 },
    { day: 'Wed', a: 35, b: 51, c: 96 },
    { day: 'Thu', a: 26, b: 43, c: 86 },
    { day: 'Fri', a: 32, b: 49, c: 100 },
    { day: 'Sat', a: 18, b: 30, c: 62 },
    { day: 'Sun', a: 8, b: 14, c: 25 },
  ],
  'This Month': [
    { day: 'W1', a: 42, b: 58, c: 74 },
    { day: 'W2', a: 38, b: 64, c: 88 },
    { day: 'W3', a: 51, b: 72, c: 96 },
    { day: 'W4', a: 28, b: 46, c: 68 },
  ],
  'This Session': [
    { day: 'Sep', a: 22, b: 34, c: 48 },
    { day: 'Oct', a: 40, b: 55, c: 72 },
    { day: 'Nov', a: 58, b: 74, c: 92 },
    { day: 'Dec', a: 46, b: 61, c: 84 },
    { day: 'Jan', a: 35, b: 49, c: 66 },
    { day: 'Feb', a: 52, b: 68, c: 90 },
    { day: 'Mar', a: 44, b: 57, c: 78 },
    { day: 'Apr', a: 38, b: 50, c: 70 },
    { day: 'May', a: 48, b: 63, c: 86 },
    { day: 'Jun', a: 41, b: 54, c: 76 },
    { day: 'Jul', a: 28, b: 40, c: 58 },
    { day: 'Aug', a: 18, b: 28, c: 42 },
  ],
}

const bars = computed(() => ACTIVITY_SERIES[period.value] || ACTIVITY_SERIES['This Week'])

const examinations = [
  { title: 'Introduction to Computer Science', college: 'Federal College of Technology', date: 'Apr 16, 2026', time: '10:00 AM – 11:30 AM', status: 'Ongoing', tone: 'ok' },
  { title: 'Engineering Mathematics II', college: 'FCT College of Engineering', date: 'Apr 16, 2026', time: '02:00 PM – 04:00 PM', status: 'Scheduled', tone: 'azure' },
  { title: 'Basic Statistics', college: 'Federal Polytechnic', date: 'Apr 15, 2026', time: '10:00 AM – 11:00 AM', status: 'Completed', tone: 'slate' },
]

const centres = [
  { name: 'Main Exam Centre', owner: 'Federal College of Technology', type: '', capacity: '500', status: 'Online', tone: 'ok' },
  { name: 'Engineering CBT Centre', owner: 'FCT College of Engineering', type: '', capacity: '300', status: 'Online', tone: 'ok' },
  { name: 'City CBT Services', owner: 'Independent operator', type: 'Commercial Centre', capacity: '1,000', status: 'Online', tone: 'ok' },
  { name: 'North District Centre', owner: 'Independent operator', type: 'Commercial Centre', capacity: '250', status: 'Syncing', tone: 'warn' },
  { name: 'West Campus Centre', owner: 'Federal Polytechnic', type: '', capacity: '400', status: 'Online', tone: 'ok' },
]

const notifications = [
  { text: 'New centre registration: City CBT Services', time: '5 min ago' },
  { text: 'Exam “CSC 101” started at Main Exam Centre', time: '10 min ago' },
  { text: 'Synchronization completed for 18 centres', time: '12 min ago' },
]

const filteredExams = computed(() => examinations.filter((e) =>
  `${e.title} ${e.college}`.toLowerCase().includes(search.value.toLowerCase()),
))

const initials = computed(() =>
  (currentUser.value?.name || 'A')
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0])
    .join('')
    .toUpperCase(),
)

const crumb = computed(() =>
  activeNav.value === 'Dashboard' ? 'Dashboard' : activeNav.value,
)

function isGroupOpen(label) {
  return openGroup.value === label
}

function toggleGroup(label) {
  openGroup.value = isGroupOpen(label) ? null : label
}

function selectNav(label) {
  if (!canAccessNav(label)) {
    activeNav.value = 'Dashboard'
    openGroup.value = null
    mobileMenu.value = false
    syncNavToLocation('Dashboard', { forceRoot: true })
    return
  }
  activeNav.value = label
  openGroup.value = groupForNav(label) ?? openGroup.value
  mobileMenu.value = false
  syncNavToLocation(label, { forceRoot: true })
}

function quickAction(label) {
  selectNav(label)
}

watch(
  [currentUser, activeNav],
  () => {
    if (currentUser.value && !canAccessNav(activeNav.value)) {
      selectNav('Dashboard')
    }
  },
  { immediate: true },
)

const dashboardQuickActions = computed(() => {
  if (isPlatformAdmin.value) {
    return [
      { label: 'Add College', icon: Building2, nav: 'Colleges' },
      { label: 'Create Exam', icon: Plus, nav: 'Exams' },
      { label: 'Manage Users', icon: Users, nav: 'Users' },
      { label: 'View Results', icon: BarChart3, nav: 'Results' },
      { label: 'System Settings', icon: Settings, nav: 'General Settings' },
    ]
  }
  const actions = [
    { label: 'Create Exam', icon: Plus, nav: 'Exams' },
    { label: 'Add Candidates', icon: Users, nav: 'Candidates' },
    { label: 'Question Bank', icon: Layers3, nav: 'Questions' },
    { label: 'Approval Queue', icon: ShieldCheck, nav: 'Approval Queue' },
    { label: 'Manage Users', icon: Users, nav: 'Users' },
  ]
  if (isDirectExamWorkflow.value) {
    return actions.filter((a) => a.nav !== 'Approval Queue')
  }
  return actions
})

const dashboardStats = computed(() => (isPlatformAdmin.value ? stats.value : collegeStats.value))

const collegeFocusItems = computed(() => {
  const items = [
    {
      label: 'Approval queue',
      value: fmtCount(liveTotals.value.queue),
      meta: 'Awaiting review / action',
      nav: 'Approval Queue',
      icon: ShieldCheck,
    },
    {
      label: 'Exam packages',
      value: fmtCount(liveTotals.value.packages),
      meta: 'Manage from Exams · View package / Mark distributed',
      nav: 'Exams',
      icon: FileText,
    },
    {
      label: 'Exam centre',
      value: homeCentre.value?.code || homeCentre.value?.name || 'Not configured',
      meta: homeCentre.value?.status
        ? `Status · ${homeCentre.value.status}`
        : 'Set up your exam centre',
      nav: 'Exams',
      icon: Server,
    },
  ]
  if (isDirectExamWorkflow.value) {
    return items.filter((item) => item.nav !== 'Approval Queue')
  }
  return items
})

const collegeNotifications = computed(() => {
  const items = []
  if ((liveTotals.value.queue || 0) > 0) {
    items.push({
      text: `${liveTotals.value.queue} examination(s) in the approval queue`,
      time: 'Needs attention',
    })
  }
  if ((liveTotals.value.packages || 0) > 0) {
    items.push({
      text: `${liveTotals.value.packages} exam package(s) — open Exams to view or mark distributed`,
      time: 'Exams',
    })
  }
  if (homeCentre.value) {
    items.push({
      text: `Exam centre ${homeCentre.value.code || homeCentre.value.name} is ${homeCentre.value.status || 'ready'}`,
      time: 'Centre',
    })
  }
  if (!items.length) {
    items.push({
      text: 'Nothing urgent right now. Create an exam or update candidates to get started.',
      time: 'Overview',
    })
  }
  return items
})

const dashboardNotifications = computed(() =>
  isPlatformAdmin.value ? notifications : collegeNotifications.value,
)

const dashboardRecentExams = computed(() => {
  if (isPlatformAdmin.value) return filteredExams.value
  return (recentExams.value || []).map((exam) => ({
    id: exam.id,
    title: exam.title,
    college: tenantLabel.value,
    status: exam.status,
    tone: examTone(exam.status),
  }))
})

function closePanels() {
  showNotifications.value = false
  accountOpen.value = false
  themeOpen.value = false
}

function chooseTheme(next) {
  setTheme(next)
  themeOpen.value = false
}
</script>

<template>
  <div v-if="bootstrapping" class="grid min-h-screen place-items-center bg-paper text-muted">
    Loading…
  </div>
  <PublicLandingView
    v-else-if="!currentUser && publicPath === '/'"
    @navigate="navigatePublic"
  />
  <PublicRegisterView
    v-else-if="!currentUser && publicPath === '/register'"
    @navigate="navigatePublic"
  />
  <LoginView
    v-else-if="!currentUser"
    @authenticated="onAuthenticated"
    @navigate="navigatePublic"
  />

  <div v-else class="app-shell flex min-h-screen flex-col">
    <AcademicBackdrop />

    <header
      ref="topbarRoot"
      class="topbar"
      :class="{ 'is-scrolled': scrolled }"
    >
      <button type="button" class="icon-btn lg:hidden" aria-label="Open navigation" @click="mobileMenu = true">
        <Menu :size="16" />
      </button>

      <div class="flex shrink-0 items-center gap-2.5">
        <span class="grid h-9 w-9 place-items-center rounded-[10px] bg-azure-50 text-azure-600" aria-hidden="true">
          <GraduationCap :size="18" />
        </span>
        <span class="hidden min-[480px]:block">
          <span class="block font-display text-[17px] font-extrabold leading-none tracking-tight text-ink">
            {{ productName }}
          </span>
          <span class="mt-1 block text-[10px] tracking-[0.18em] text-faint uppercase">
            {{ productTagline }}
          </span>
        </span>
      </div>

      <label class="search-box mx-1 hidden md:flex">
        <Search :size="14" />
        <input
          v-model="search"
          type="search"
          :placeholder="isPlatformAdmin ? 'Search colleges, exams, candidates…' : 'Search exams, candidates, questions…'"
          aria-label="Search"
        />
        <kbd>⌘K</kbd>
      </label>

      <div class="ml-auto flex items-center gap-1.5 sm:gap-2">
        <span class="env-pill" title="Online">
          <span class="env-dot" aria-hidden="true" />
          <span class="text-[12.5px] font-semibold text-ink">Online</span>
        </span>

        <button type="button" class="icon-btn" aria-label="Help">
          <CircleHelp :size="16" />
        </button>

        <div class="relative">
          <button
            type="button"
            class="icon-btn"
            aria-label="Choose theme"
            :title="`${activeTheme.label} theme`"
            :aria-expanded="themeOpen"
            @click="themeOpen = !themeOpen; showNotifications = false; accountOpen = false"
          >
            <component :is="activeTheme.icon" :size="16" />
          </button>
          <div v-if="themeOpen" class="topbar-menu w-[180px]" role="menu" aria-label="Theme">
            <div class="p-1.5">
              <button
                v-for="option in themeOptions"
                :key="option.id"
                type="button"
                class="topbar-menu-item"
                :class="theme === option.id ? 'bg-azure-50 text-azure-600' : ''"
                role="menuitemradio"
                :aria-checked="theme === option.id"
                @click="chooseTheme(option.id)"
              >
                <component :is="option.icon" :size="14" />
                <span class="flex-1 text-left">{{ option.label }}</span>
                <span v-if="theme === option.id" class="text-[11px] font-bold text-azure-600">Saved</span>
              </button>
            </div>
          </div>
        </div>

        <div class="relative">
          <button
            type="button"
            class="icon-btn relative"
            aria-label="Notifications"
            :aria-expanded="showNotifications"
            @click="showNotifications = !showNotifications; accountOpen = false; themeOpen = false"
          >
            <Bell :size="16" />
            <span class="absolute right-2.5 top-2.5 h-1.5 w-1.5 rounded-full bg-danger" />
          </button>
          <div v-if="showNotifications" class="topbar-menu topbar-menu-wide" role="menu">
            <div class="border-b border-line px-3 py-2.5">
              <p class="text-[12px] font-semibold text-ink">Notifications</p>
            </div>
            <div class="max-h-72 overflow-y-auto thin-scroll py-1">
              <button
                v-for="n in dashboardNotifications"
                :key="n.text"
                type="button"
                class="topbar-menu-item"
                role="menuitem"
                @click="closePanels"
              >
                <span class="min-w-0 flex-1 text-left">
                  <span class="block text-[12.5px] font-semibold text-ink">{{ n.text }}</span>
                  <span class="mt-0.5 block text-[11px] text-muted">{{ n.time }}</span>
                </span>
              </button>
            </div>
          </div>
        </div>

        <div class="relative">
          <button
            type="button"
            class="ml-0.5 flex items-center gap-2.5 rounded-full py-1 pl-1 pr-2 text-left transition-colors hover:bg-azure-50 sm:pr-3"
            aria-label="Account menu"
            :aria-expanded="accountOpen"
            @click="accountOpen = !accountOpen; showNotifications = false; themeOpen = false"
          >
            <span class="grid h-9 w-9 place-items-center rounded-full bg-navy-800 text-[11px] font-bold text-white dark:bg-azure-600">
              {{ initials }}
            </span>
            <span class="hidden min-w-0 lg:block">
              <span class="block truncate text-[13px] font-semibold leading-tight text-ink">
                {{ currentUser.name }}
              </span>
              <span class="block truncate text-[12px] text-muted">{{ accountRoleLabel }}</span>
            </span>
            <ChevronDown :size="12" class="hidden text-faint lg:block" />
          </button>
          <div v-if="accountOpen" class="topbar-menu" role="menu">
            <div class="border-b border-line px-3 py-2.5">
              <p class="truncate text-[13px] font-semibold text-ink">{{ currentUser.name }}</p>
              <p class="truncate text-[11px] text-muted">{{ currentUser.email }}</p>
            </div>
            <div class="p-1.5">
              <button type="button" class="topbar-menu-item text-danger" role="menuitem" @click="logout">
                <LogOut :size="14" />
                Sign out
              </button>
            </div>
          </div>
        </div>
      </div>
    </header>

    <div class="relative z-[1] flex min-h-0 flex-1">
      <button
        v-if="mobileMenu"
        type="button"
        class="sidebar-backdrop"
        aria-label="Close navigation"
        @click="mobileMenu = false"
      />

      <aside class="sidebar" :class="{ 'sidebar-open': mobileMenu }" aria-label="Primary">
        <div class="mb-3 flex items-center justify-between gap-2 px-1 lg:hidden">
          <p class="text-[12px] font-semibold text-ink">Navigation</p>
          <button type="button" class="icon-btn" aria-label="Close navigation" @click="mobileMenu = false">
            <X :size="16" />
          </button>
        </div>

        <button type="button" class="sidebar-brand">
          <span class="sidebar-brand-mark">{{ isPlatformAdmin ? 'FC' : collegeBrandMark }}</span>
          <span class="min-w-0 flex-1">
            <b class="block truncate text-[13px] font-semibold tracking-[-0.02em] text-ink">
              {{ isPlatformAdmin ? 'Federal CBT Platform' : tenantLabel }}
            </b>
            <small class="block truncate text-[11.5px] text-muted">
              {{ isPlatformAdmin ? 'Multi-institution testing' : 'Examination portal' }}
            </small>
          </span>
          <ChevronDown :size="12" class="shrink-0 text-faint" />
        </button>

        <nav class="thin-scroll flex-1 space-y-0.5 overflow-y-auto pb-3 text-[14px]" aria-label="Main navigation">
          <div v-for="(section, sectionIndex) in visibleNavGroups" :key="section.label">
            <div
              class="mb-1.5 px-3 text-[11px] font-semibold tracking-[0.08em] text-muted uppercase"
              :class="sectionIndex === 0 ? 'mt-0.5' : 'mt-4'"
            >
              {{ section.label }}
            </div>
            <ul class="space-y-0.5">
              <li v-for="item in section.items" :key="item.label">
                <template v-if="item.children">
                  <button
                    type="button"
                    class="nav-link flex w-full items-center justify-between px-3 py-2 transition-colors"
                    :aria-expanded="isGroupOpen(item.label)"
                    @click="toggleGroup(item.label)"
                  >
                    <span class="flex items-center gap-3">
                      <component :is="item.icon" :size="16" />
                      {{ item.label }}
                    </span>
                    <ChevronDown
                      :size="12"
                      class="transition-transform"
                      :class="isGroupOpen(item.label) ? 'rotate-180' : ''"
                    />
                  </button>
                  <Transition name="submenu">
                    <ul v-if="isGroupOpen(item.label)" class="submenu-rail mt-0.5">
                      <li v-for="child in item.children" :key="child">
                        <button
                          type="button"
                          class="flex w-full items-center gap-2 px-3 py-2 text-left transition-colors"
                          :class="activeNav === child ? 'nav-active' : 'nav-link'"
                          @click="selectNav(child)"
                        >
                          <span class="truncate">{{ child }}</span>
                        </button>
                      </li>
                    </ul>
                  </Transition>
                </template>
                <button
                  v-else
                  type="button"
                  class="flex w-full items-center gap-3 px-3 py-2 text-left transition-colors"
                  :class="activeNav === item.label ? 'nav-active' : 'nav-link'"
                  @click="selectNav(item.label)"
                >
                  <component :is="item.icon" :size="16" />
                  {{ item.label }}
                </button>
              </li>
            </ul>
          </div>
        </nav>

        <div class="help-card mt-auto">
          <strong>{{ currentUser.name }}</strong>
          <p>{{ currentUser.email }}</p>
          <div class="relative z-10">
            <button type="button" class="help-support" @click="logout">
              Sign out
              <LogOut :size="12" />
            </button>
          </div>
          <svg class="help-art" viewBox="0 0 88 72" aria-hidden="true">
            <circle cx="58" cy="46" r="22" fill="#d7e7ff" />
            <circle cx="54" cy="28" r="10" fill="#8eb6f5" />
            <path d="M40 44c2-8 8-12 14-12s12 4 14 12" fill="#0a6bff" />
            <rect x="44" y="22" width="20" height="8" rx="4" fill="#0b1e4b" />
          </svg>
        </div>
      </aside>

      <div class="main-stage flex min-w-0 flex-1 flex-col">
        <main class="flex-1 px-4 py-5 sm:px-5 lg:px-6 lg:py-5">
          <div class="mx-auto w-full max-w-stage">
            <nav class="page-breadcrumb mb-4" aria-label="Breadcrumb">
              <button type="button" class="page-breadcrumb-link" @click="selectNav('Dashboard')">
                Home
              </button>
              <ChevronDown :size="10" class="-rotate-90 text-faint" aria-hidden="true" />
              <span class="page-breadcrumb-current">{{ crumb }}</span>
            </nav>

            <CollegesView v-if="activeNav === 'Colleges'" />
            <UsersView v-else-if="activeNav === 'Users'" />
            <RolesPermissionsView
              v-else-if="['Roles', 'Permissions', 'Scope'].includes(activeNav)"
              :page="activeNav === 'Scope' ? 'scope' : activeNav.toLowerCase()"
              :key="activeNav"
            />
            <AcademicView
              v-else-if="['Faculties', 'Departments', 'Programmes', 'Courses', 'Sessions', 'Semesters', 'Levels'].includes(activeNav)"
              :entity="activeNav.toLowerCase()"
              :key="activeNav"
            />
            <CandidatesView v-else-if="activeNav === 'Candidates'" />
            <QuestionsView v-else-if="activeNav === 'Questions'" />
            <QuestionBanksView v-else-if="activeNav === 'Banks'" />
            <QuestionTopicsView v-else-if="activeNav === 'Topics'" />
            <ExaminationsView v-else-if="activeNav === 'Exams'" />
            <ApprovalQueueView v-else-if="activeNav === 'Approval Queue'" />
            <ResultsView v-else-if="activeNav === 'Results'" />
            <AnalyticsView v-else-if="activeNav === 'Analytics'" />
            <ReportsView v-else-if="activeNav === 'Reports'" />
            <LiveMonitoringView v-else-if="activeNav === 'Live Monitoring'" />
            <GeneralSettingsView v-else-if="activeNav === 'General Settings'" />

            <PanelCard
              v-else-if="COMING_SOON_NAV.has(activeNav)"
              :title="activeNav"
              :hint="activeNav"
              body-class="px-5 py-14 text-center"
            >
              <p class="text-[15px] font-semibold text-ink">Coming soon</p>
              <p class="mx-auto mt-2 max-w-md text-[13px] text-muted">
                {{ activeNav }} is planned for a future release. Use the sidebar to open modules that are available today.
              </p>
            </PanelCard>

            <template v-else-if="activeNav === 'Dashboard'">
              <PageHeader
                :title="dashboardHeader.title"
                :description="dashboardHeader.description"
                :icon="LayoutDashboard"
              >
                <template v-if="isPlatformAdmin" #actions>
                  <label class="btn btn-secondary gap-2">
                    <CalendarDays :size="14" />
                    <select v-model="session" class="border-0 bg-transparent outline-none" data-no-select2 aria-label="Academic session">
                      <option>2024/2025</option>
                      <option>2025/2026</option>
                      <option>2026/2027</option>
                    </select>
                  </label>
                </template>
              </PageHeader>

              <section
                class="mb-4 grid gap-3 sm:grid-cols-2"
                :class="isPlatformAdmin ? 'xl:grid-cols-5' : 'xl:grid-cols-4'"
                aria-label="Key metrics"
              >
                <article
                  v-for="stat in dashboardStats"
                  :key="stat.label"
                  class="panel kpi-card flex items-start gap-3.5 p-4"
                >
                  <span class="kpi-icon">
                    <component :is="stat.icon" :size="16" stroke-width="2.15" />
                  </span>
                  <div class="min-w-0">
                    <p class="text-[11px] font-semibold uppercase tracking-[0.08em] text-faint">{{ stat.label }}</p>
                    <p class="mt-1.5 font-display text-[22px] font-bold leading-none tracking-tight text-ink">
                      {{
                        liveStatsLoading && stat.label !== 'Submissions' && stat.value === '—'
                          ? '…'
                          : stat.value
                      }}
                    </p>
                    <p class="mt-1.5 flex items-center gap-1 text-[12px] text-muted">
                      <ArrowUpRight v-if="stat.note !== 'Coming soon'" :size="12" class="text-ok" />
                      {{ liveStatsLoading && stat.value === '—' ? 'Loading…' : stat.note }}
                    </p>
                  </div>
                </article>
              </section>

              <section v-if="isPlatformAdmin" class="mb-4 grid gap-4 xl:grid-cols-3">
                <PanelCard title="Examination activity" class="xl:col-span-2" body-class="p-4">
                  <template #actions>
                    <div class="flex gap-1">
                      <button
                        v-for="p in ['This Week', 'This Month', 'This Session']"
                        :key="p"
                        type="button"
                        class="btn btn-sm"
                        :class="period === p ? 'btn-primary' : 'btn-secondary'"
                        @click="period = p"
                      >
                        {{ p }}
                      </button>
                    </div>
                  </template>
                  <div class="mb-3 flex flex-wrap items-center gap-3 text-[11px] font-semibold text-muted">
                    <span class="inline-flex items-center gap-1.5">
                      <i class="inline-block h-2 w-2 rounded-sm bg-azure-100" /> Scheduled
                    </span>
                    <span class="inline-flex items-center gap-1.5">
                      <i class="inline-block h-2 w-2 rounded-sm bg-azure-500" /> Active
                    </span>
                    <span class="inline-flex items-center gap-1.5">
                      <i class="inline-block h-2 w-2 rounded-sm bg-navy-800" /> Completed
                    </span>
                  </div>
                  <div class="flex h-48 items-end gap-3">
                    <div
                      v-for="bar in bars"
                      :key="`${period}-${bar.day}`"
                      class="flex flex-1 flex-col items-center gap-2"
                    >
                      <div class="flex h-40 w-full items-end justify-center gap-1">
                        <i
                          class="activity-bar block w-2 rounded-sm bg-azure-100"
                          :style="{ height: `${bar.a}%` }"
                        />
                        <i
                          class="activity-bar block w-2 rounded-sm bg-azure-500"
                          :style="{ height: `${bar.b}%` }"
                        />
                        <i
                          class="activity-bar block w-2 rounded-sm bg-navy-800"
                          :style="{ height: `${bar.c}%` }"
                        />
                      </div>
                      <span class="text-[11px] font-semibold text-faint">{{ bar.day }}</span>
                    </div>
                  </div>
                </PanelCard>

                <PanelCard title="Platform health" body-class="p-2">
                  <div class="space-y-1">
                    <div
                      v-for="row in [
                        { icon: Server, label: 'API Gateway', value: 'Running', meta: '42 ms' },
                        { icon: Database, label: 'Database', value: 'Healthy', meta: '3.2 ms' },
                        { icon: Users, label: 'Queue Workers', value: 'Running', meta: '12 jobs' },
                        { icon: Cloud, label: 'File Storage', value: 'Healthy', meta: '98.6%' },
                        { icon: RefreshCw, label: 'Sync Service', value: 'Running', meta: 'Active' },
                      ]"
                      :key="row.label"
                      class="flex items-center gap-3 rounded-[10px] px-3 py-2.5 hover:bg-canvas/70"
                    >
                      <component :is="row.icon" :size="15" class="text-azure-600" />
                      <span class="min-w-0 flex-1 text-[13px] font-medium text-ink">{{ row.label }}</span>
                      <b class="text-[12px] text-ok">{{ row.value }}</b>
                      <small class="w-14 text-right text-[11px] text-faint">{{ row.meta }}</small>
                    </div>
                  </div>
                </PanelCard>
              </section>

              <section v-else class="mb-4 grid gap-4 xl:grid-cols-3">
                <PanelCard title="At a glance" class="xl:col-span-2" body-class="p-2">
                  <div class="grid gap-2 sm:grid-cols-3">
                    <button
                      v-for="item in collegeFocusItems"
                      :key="item.label"
                      type="button"
                      class="rounded-[12px] border border-line bg-panel px-3 py-3 text-left transition hover:border-line-strong hover:bg-azure-50"
                      @click="quickAction(item.nav)"
                    >
                      <span class="mb-3 grid h-9 w-9 place-items-center rounded-tile bg-azure-50 text-azure-600">
                        <component :is="item.icon" :size="16" />
                      </span>
                      <p class="text-[11px] font-semibold uppercase tracking-[0.08em] text-faint">{{ item.label }}</p>
                      <p class="mt-1 truncate font-display text-[18px] font-bold text-ink">{{ item.value }}</p>
                      <p class="mt-1 text-[12px] text-muted">{{ item.meta }}</p>
                    </button>
                  </div>
                </PanelCard>

                <PanelCard title="Getting started" body-class="p-4">
                  <p class="text-[13px] text-muted">
                    Prepare candidates, author questions, then configure and approve examinations for delivery.
                  </p>
                  <div class="mt-4 flex flex-col gap-2">
                    <button type="button" class="btn btn-primary" @click="selectNav('Exams')">
                      Open examinations
                    </button>
                    <button type="button" class="btn btn-secondary" @click="selectNav('Candidates')">
                      Manage candidates
                    </button>
                  </div>
                </PanelCard>
              </section>

              <section class="mb-4 grid gap-4 xl:grid-cols-2">
                <PanelCard title="Recent examinations" :hint="`${dashboardRecentExams.length}`">
                  <template #actions>
                    <button type="button" class="btn btn-sm btn-secondary" @click="selectNav('Exams')">
                      View all <ArrowUpRight :size="14" />
                    </button>
                  </template>
                  <div v-if="!dashboardRecentExams.length" class="px-4 py-8 text-center text-[13px] text-muted">
                    {{ liveStatsLoading ? 'Loading examinations…' : 'No examinations yet. Create your first exam to begin.' }}
                  </div>
                  <div v-else class="overflow-x-auto">
                    <table class="w-full border-collapse text-left">
                      <thead>
                        <tr class="border-b border-line">
                          <th class="micro-sm px-4 py-2.5 text-faint">Title</th>
                          <th v-if="isPlatformAdmin" class="micro-sm px-4 py-2.5 text-faint">College</th>
                          <th class="micro-sm px-4 py-2.5 text-faint">Status</th>
                        </tr>
                      </thead>
                      <tbody>
                        <tr
                          v-for="exam in dashboardRecentExams"
                          :key="exam.id || exam.title"
                          class="border-b border-line/70 last:border-0"
                        >
                          <td class="px-4 py-3">
                            <b class="block text-[12.5px] text-ink">{{ exam.title }}</b>
                          </td>
                          <td v-if="isPlatformAdmin" class="px-4 py-3 text-[12px] text-muted">{{ exam.college }}</td>
                          <td class="px-4 py-3">
                            <span class="status-pill" :class="`pill-${exam.tone}`">{{ exam.status }}</span>
                          </td>
                        </tr>
                      </tbody>
                    </table>
                  </div>
                </PanelCard>

                <PanelCard v-if="isPlatformAdmin" title="Centre status" hint="(18)">
                  <template #actions>
                    <button type="button" class="btn btn-sm btn-secondary" @click="selectNav('Colleges')">
                      View colleges <ArrowUpRight :size="14" />
                    </button>
                  </template>
                  <div class="overflow-x-auto">
                    <table class="w-full border-collapse text-left">
                      <thead>
                        <tr class="border-b border-line">
                          <th class="micro-sm px-4 py-2.5 text-faint">Centre</th>
                          <th class="micro-sm px-4 py-2.5 text-faint">Capacity</th>
                          <th class="micro-sm px-4 py-2.5 text-faint">Status</th>
                        </tr>
                      </thead>
                      <tbody>
                        <tr
                          v-for="centre in centres"
                          :key="centre.name"
                          class="border-b border-line/70 last:border-0"
                        >
                          <td class="px-4 py-3">
                            <b class="block text-[12.5px] text-ink">{{ centre.name }}</b>
                            <small class="text-[11px] text-muted">{{ centre.type || centre.owner }}</small>
                          </td>
                          <td class="px-4 py-3 font-mono text-[12px] text-muted">{{ centre.capacity }}</td>
                          <td class="px-4 py-3">
                            <span class="status-pill" :class="`pill-${centre.tone}`">{{ centre.status }}</span>
                          </td>
                        </tr>
                      </tbody>
                    </table>
                  </div>
                </PanelCard>

                <PanelCard v-else title="Exam centre" :hint="homeCentre ? 'Ready' : 'Setup'">
                  <div v-if="homeCentre" class="px-4 py-4">
                    <p class="font-mono text-[12.5px] font-semibold text-ink">{{ homeCentre.code }}</p>
                    <p class="mt-1 text-[14px] font-semibold text-ink">{{ homeCentre.name }}</p>
                    <p class="mt-2 text-[12px] text-muted">
                      Status
                      <span class="status-pill ml-2" :class="homeCentre.status === 'active' ? 'pill-ok' : 'pill-warn'">
                        {{ homeCentre.status }}
                      </span>
                    </p>
                    <p class="mt-3 text-[12.5px] text-muted">
                      This is where candidates sit examinations. Keep the centre server online before an exam window.
                    </p>
                  </div>
                  <div v-else class="px-4 py-8 text-center text-[13px] text-muted">
                    {{ liveStatsLoading ? 'Loading centre…' : 'Exam centre is not configured yet. Contact your systems team if this persists.' }}
                  </div>
                </PanelCard>
              </section>

              <section class="mb-4 grid gap-4 xl:grid-cols-3">
                <PanelCard title="Quick actions" class="xl:col-span-2" body-class="p-3">
                  <div class="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
                    <button
                      v-for="action in dashboardQuickActions"
                      :key="action.label"
                      type="button"
                      class="flex items-center gap-3 rounded-[12px] border border-line bg-panel px-3 py-3 text-left transition hover:border-line-strong hover:bg-azure-50"
                      @click="quickAction(action.nav)"
                    >
                      <span class="grid h-9 w-9 place-items-center rounded-tile bg-azure-50 text-azure-600">
                        <component :is="action.icon" :size="16" />
                      </span>
                      <b class="text-[13px] text-ink">{{ action.label }}</b>
                    </button>
                  </div>
                </PanelCard>

                <PanelCard title="Recent notifications" body-class="p-2">
                  <div class="space-y-1">
                    <div
                      v-for="n in dashboardNotifications"
                      :key="n.text"
                      class="rounded-[10px] px-3 py-2.5 hover:bg-canvas/70"
                    >
                      <p class="text-[12.5px] font-semibold text-ink">{{ n.text }}</p>
                      <p class="mt-0.5 text-[11px] text-muted">{{ n.time }}</p>
                    </div>
                  </div>
                </PanelCard>
              </section>

              <footer class="flex flex-wrap items-center justify-between gap-2 pb-2 text-[12px] text-faint">
                <span>
                  <template v-if="isPlatformAdmin">
                    CBT Central Core <b class="text-muted">v1.0.0</b> · Federal CBT Platform
                  </template>
                  <template v-else>
                    {{ tenantLabel }} · Examination portal
                  </template>
                </span>
                <span class="inline-flex items-center gap-1">
                  <ShieldCheck :size="13" />
                  {{ isPlatformAdmin ? 'Secure platform · All systems operational' : 'Secure · All systems operational' }}
                </span>
              </footer>
            </template>
          </div>
        </main>
      </div>
    </div>
  </div>
</template>
