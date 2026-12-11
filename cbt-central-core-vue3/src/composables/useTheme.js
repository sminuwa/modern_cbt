import { computed, ref } from 'vue'

const STORAGE_KEY = 'cbt-theme'
const browser = typeof window !== 'undefined'

const theme = ref('light')
const systemPrefersDark = ref(false)

let media = null

const isDark = computed(
  () => theme.value === 'dark' || (theme.value === 'system' && systemPrefersDark.value),
)

function apply() {
  if (!browser) return

  document.documentElement.classList.toggle('dark', isDark.value)
  document.documentElement.style.colorScheme = isDark.value ? 'dark' : 'light'
  document
    .querySelector('meta[name="theme-color"]')
    ?.setAttribute('content', isDark.value ? '#071226' : '#0B1E4B')
}

function handleSystemChange(event) {
  systemPrefersDark.value = event.matches
  if (theme.value === 'system') apply()
}

function init() {
  if (!browser || media) return

  try {
    const stored = localStorage.getItem(STORAGE_KEY)
    if (stored === 'light' || stored === 'dark' || stored === 'system') {
      theme.value = stored
    }
  } catch {
    // ignore
  }

  media = window.matchMedia('(prefers-color-scheme: dark)')
  systemPrefersDark.value = media.matches
  media.addEventListener('change', handleSystemChange)
  apply()
}

function setTheme(next) {
  theme.value = next
  if (browser) {
    try {
      localStorage.setItem(STORAGE_KEY, next)
    } catch {
      // ignore
    }
  }
  apply()
}

init()

export function useTheme() {
  return { theme, isDark, setTheme }
}
