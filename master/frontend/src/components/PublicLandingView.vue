<script setup>
import { computed } from 'vue'
import {
  ArrowRight,
  BarChart3,
  Building2,
  Check,
  ChevronDown,
  ClipboardList,
  Download,
  Github,
  GraduationCap,
  Monitor,
  Play,
  PlayCircle,
  Server,
  Shield,
  Users,
  Wifi,
} from 'lucide-vue-next'

const emit = defineEmits(['navigate'])

const githubUrl = 'https://github.com/sminuwa/modern_cbt'
const releasesUrl = 'https://github.com/sminuwa/modern_cbt/releases'

const platforms = [
  { id: 'windows', label: 'Windows' },
  { id: 'mac', label: 'macOS' },
  { id: 'linux', label: 'Linux' },
]

function detectPlatform() {
  if (typeof navigator === 'undefined') return 'linux'
  const uaData = navigator.userAgentData
  const platform = String(uaData?.platform || navigator.platform || '').toLowerCase()
  const ua = String(navigator.userAgent || '').toLowerCase()
  if (platform.includes('win') || ua.includes('windows')) return 'windows'
  if (
    platform.includes('mac') ||
    platform.includes('iphone') ||
    platform.includes('ipad') ||
    ua.includes('macintosh') ||
    ua.includes('mac os')
  ) {
    return 'mac'
  }
  return 'linux'
}

const visitorOs = detectPlatform()

const primaryDownload = computed(() => {
  const primary = platforms.find((p) => p.id === visitorOs) || platforms[2]
  const others = platforms.filter((p) => p.id !== primary.id)
  return {
    id: primary.id,
    label: `Download for ${primary.label}`,
    others,
  }
})

const features = [
  { icon: Monitor, label: 'Create & Manage Exams' },
  { icon: Users, label: 'Manage Candidates' },
  { icon: Shield, label: 'Secure & Reliable' },
  { icon: Wifi, label: 'Online or Offline' },
  { icon: BarChart3, label: 'Reports & Results' },
]

const steps = [
  {
    n: '1',
    icon: Building2,
    title: 'Register Your College',
    body: 'Create a free college registration — your institution is active right away.',
  },
  {
    n: '2',
    icon: ClipboardList,
    title: 'Configure Your Exams',
    body: 'After activation, set up subjects, questions, schedules, and rules in Central Core.',
  },
  {
    n: '3',
    icon: Download,
    title: 'Download & Install',
    body: 'Install Centre Manager and Candidate Client for your exam halls.',
  },
  {
    n: '4',
    icon: PlayCircle,
    title: 'Run Your Exam',
    body: 'Start the centre service, join candidate PCs, and go live on exam day.',
  },
]

function go(path) {
  emit('navigate', path)
}

function scrollTo(id) {
  document.getElementById(id)?.scrollIntoView({ behavior: 'smooth', block: 'start' })
}
</script>

<template>
  <div class="public-site">
    <header class="pl-nav">
      <button type="button" class="pl-brand" @click="go('/')">
        <span class="pl-brand-mark" aria-hidden="true">CBT</span>
        <span class="pl-brand-text">
          <strong>CBT Exam Suite</strong>
        </span>
      </button>

      <nav class="pl-nav-links" aria-label="Primary">
        <button type="button" class="pl-nav-link" @click="scrollTo('top')">Home</button>
        <button type="button" class="pl-nav-link" @click="scrollTo('features')">Features</button>
        <button type="button" class="pl-nav-link" @click="scrollTo('how')">How It Works</button>
        <button type="button" class="pl-nav-link" @click="scrollTo('downloads')">Downloads</button>
        <button type="button" class="pl-nav-link" @click="scrollTo('support')">Support</button>
      </nav>

      <div class="pl-nav-actions">
        <a
          class="pl-nav-github"
          :href="githubUrl"
          target="_blank"
          rel="noopener noreferrer"
        >
          <Github :size="15" aria-hidden="true" />
          Open Source
        </a>
        <button type="button" class="pl-btn pl-btn-ghost" @click="go('/login')">Login</button>
        <button type="button" class="pl-btn pl-btn-primary" @click="go('/register')">
          Register Your College
        </button>
      </div>
    </header>

    <main id="top">
      <section class="pl-hero" aria-label="Introduction">
        <div class="pl-hero-copy">
          <h1>A Complete, Free CBT Exam Platform for Colleges.</h1>
          <p class="pl-hero-lede">
            Create, manage, and deliver secure computer-based examinations —
            online or offline — at no cost.
          </p>
          <div class="pl-hero-actions">
            <button type="button" class="pl-btn pl-btn-primary pl-btn-lg" @click="go('/register')">
              Register Your College
              <ArrowRight :size="16" aria-hidden="true" />
            </button>
            <button type="button" class="pl-btn pl-btn-secondary pl-btn-lg" @click="scrollTo('how')">
              <Play :size="15" aria-hidden="true" />
              Watch Demo
            </button>
          </div>
          <ul class="pl-trust" aria-label="Highlights">
            <li><Check :size="15" aria-hidden="true" /> 100% Free</li>
            <li><Check :size="15" aria-hidden="true" /> Open Source</li>
            <li><Check :size="15" aria-hidden="true" /> Built for Colleges</li>
          </ul>
        </div>

        <div class="pl-hero-stage" aria-hidden="true">
          <div class="pl-stage-glow" />
          <div class="pl-laptop pl-laptop-manager">
            <div class="pl-laptop-bezel">
              <span class="pl-laptop-cam" />
              <div class="pl-manager-ui">
                <aside class="pl-manager-side">
                  <span class="pl-manager-logo">CBT</span>
                  <span class="is-active">Overview</span>
                  <span>Examinations</span>
                  <span>Candidate PCs</span>
                  <span>Server &amp; Network</span>
                  <span>Settings</span>
                  <span>Reports</span>
                </aside>
                <div class="pl-manager-main">
                  <p class="pl-manager-kicker">Centre Manager</p>
                  <strong>Centre is Ready</strong>
                  <ul>
                    <li><i /><span>Exam Service</span><em>Online</em></li>
                    <li><i /><span>Database</span><em>Healthy</em></li>
                    <li><i /><span>Network</span><em>Stable</em></li>
                    <li><i /><span>Candidate PCs</span><em>24 ready</em></li>
                  </ul>
                </div>
              </div>
            </div>
            <div class="pl-laptop-base"><span /></div>
          </div>

          <div class="pl-laptop pl-laptop-client">
            <div class="pl-laptop-bezel">
              <span class="pl-laptop-cam" />
              <div class="pl-client-ui">
                <header>
                  <span>CSC 201 · Mid-Semester</span>
                  <em>01:20:36</em>
                </header>
                <p class="pl-client-q">
                  Which sorting algorithm has average time complexity O(n log n)?
                </p>
                <div class="pl-client-opts">
                  <span>A. Bubble sort</span>
                  <span class="is-picked">B. Merge sort</span>
                  <span>C. Insertion sort</span>
                  <span>D. Linear search</span>
                </div>
                <footer>
                  <span>Previous</span>
                  <span class="is-next">Next</span>
                </footer>
              </div>
            </div>
            <div class="pl-laptop-base"><span /></div>
          </div>
        </div>
      </section>

      <section id="features" class="pl-features" aria-label="Features">
        <ul class="pl-features-row">
          <li v-for="item in features" :key="item.label">
            <span class="pl-feature-icon" aria-hidden="true">
              <component :is="item.icon" :size="18" stroke-width="2" />
            </span>
            <span>{{ item.label }}</span>
          </li>
        </ul>
      </section>

      <section id="how" class="pl-section" aria-labelledby="how-heading">
        <div class="pl-section-inner">
          <h2 id="how-heading">How It Works</h2>
          <p class="pl-section-lede">
            From application to exam day in four clear steps.
          </p>
          <ol class="pl-how">
            <li v-for="(step, idx) in steps" :key="step.n">
              <div class="pl-how-card">
                <span class="pl-how-num" aria-hidden="true">
                  <component :is="step.icon" :size="18" stroke-width="2" />
                </span>
                <strong>{{ step.title }}</strong>
                <p>{{ step.body }}</p>
              </div>
              <span v-if="idx < steps.length - 1" class="pl-how-arrow" aria-hidden="true">→</span>
            </li>
          </ol>
        </div>
      </section>

      <section id="downloads" class="pl-section pl-section-soft" aria-labelledby="dl-heading">
        <div class="pl-section-inner">
          <h2 id="dl-heading">Download CBT Applications</h2>
          <p class="pl-section-lede">
            Centre software for hall operators and the Candidate Client for exam PCs.
            Builds are published with the open-source project.
          </p>
          <div class="pl-download-grid">
            <article class="pl-download-card">
              <div class="pl-download-top">
                <div class="pl-download-icon" aria-hidden="true">
                  <Server :size="22" />
                </div>
                <p class="pl-download-role">Administrators</p>
              </div>
              <h3>Centre Manager</h3>
              <p>Run the hall service, sync exams, and monitor sittings from one console.</p>
              <a
                class="pl-btn pl-btn-primary pl-download-cta"
                :href="releasesUrl"
                target="_blank"
                rel="noopener noreferrer"
              >
                {{ primaryDownload.label }}
                <ChevronDown :size="15" aria-hidden="true" />
              </a>
              <ul class="pl-download-os" aria-label="Other platforms">
                <li v-for="os in primaryDownload.others" :key="`mgr-${os.id}`">{{ os.label }}</li>
              </ul>
            </article>
            <article class="pl-download-card">
              <div class="pl-download-top">
                <div class="pl-download-icon" aria-hidden="true">
                  <GraduationCap :size="22" />
                </div>
                <p class="pl-download-role">Exam PCs</p>
              </div>
              <h3>Candidate Client</h3>
              <p>Secure fullscreen delivery with offline-tolerant autosave for candidates.</p>
              <a
                class="pl-btn pl-btn-primary pl-download-cta"
                :href="releasesUrl"
                target="_blank"
                rel="noopener noreferrer"
              >
                {{ primaryDownload.label }}
                <ChevronDown :size="15" aria-hidden="true" />
              </a>
              <ul class="pl-download-os" aria-label="Other platforms">
                <li v-for="os in primaryDownload.others" :key="`cli-${os.id}`">{{ os.label }}</li>
              </ul>
            </article>
          </div>
        </div>
      </section>

      <section id="support" class="pl-section" aria-labelledby="cta-heading">
        <div class="pl-cta-band">
          <div class="pl-cta-art" aria-hidden="true">
            <Building2 :size="72" stroke-width="1.25" />
          </div>
          <div class="pl-cta-copy">
            <h2 id="cta-heading">Ready to get started?</h2>
            <button type="button" class="pl-btn pl-btn-primary pl-btn-lg" @click="go('/register')">
              Register Your College
              <ArrowRight :size="16" aria-hidden="true" />
            </button>
          </div>
          <ul class="pl-cta-checks">
            <li><Check :size="16" aria-hidden="true" /> Free for all colleges</li>
            <li><Check :size="16" aria-hidden="true" /> Quick and easy setup</li>
            <li><Check :size="16" aria-hidden="true" /> Ongoing updates and support</li>
          </ul>
        </div>
      </section>
    </main>

    <footer class="pl-footer" aria-label="Site footer">
      <div class="pl-footer-inner">
        <div class="pl-footer-brand">
          <span class="pl-brand-mark" aria-hidden="true">CBT</span>
          <div>
            <strong>CBT Exam Suite</strong>
            <p>Free computer-based testing for colleges — Central Core, Centre Manager, and Candidate Client.</p>
          </div>
        </div>

        <nav class="pl-footer-cols" aria-label="Footer">
          <div>
            <h3>Product</h3>
            <button type="button" @click="scrollTo('features')">Features</button>
            <button type="button" @click="scrollTo('how')">How It Works</button>
            <button type="button" @click="scrollTo('downloads')">Downloads</button>
          </div>
          <div>
            <h3>Get started</h3>
            <button type="button" @click="go('/register')">Register College</button>
            <button type="button" @click="go('/login')">Staff login</button>
            <a :href="releasesUrl" target="_blank" rel="noopener noreferrer">Releases</a>
          </div>
          <div>
            <h3>Community</h3>
            <a :href="githubUrl" target="_blank" rel="noopener noreferrer">GitHub</a>
            <button type="button" @click="scrollTo('support')">Support</button>
          </div>
        </nav>
      </div>

      <div class="pl-footer-bar">
        <span>© {{ new Date().getFullYear() }} CBT Exam Suite · Open source for colleges</span>
        <div class="pl-footer-bar-links">
          <a :href="githubUrl" target="_blank" rel="noopener noreferrer">Open Source</a>
          <button type="button" @click="go('/login')">Login</button>
        </div>
      </div>
    </footer>
  </div>
</template>
