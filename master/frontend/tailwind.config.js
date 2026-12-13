/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{vue,js,ts,jsx,tsx}'],
  darkMode: 'class',
  theme: {
    extend: {
      fontFamily: {
        sans: ['Inter', 'ui-sans-serif', 'system-ui', 'sans-serif'],
        display: ['Montserrat', 'Inter', 'ui-sans-serif', 'system-ui', 'sans-serif'],
        mono: ['ui-monospace', 'SFMono-Regular', 'Menlo', 'monospace'],
      },
      colors: {
        navy: {
          950: '#050f26',
          900: '#0b1e4b',
          800: '#0b1e4b',
          700: '#102a66',
          600: '#1a3a80',
          500: '#2c4d99',
        },
        azure: {
          700: 'var(--color-azure-700)',
          600: 'var(--color-azure-600)',
          500: 'var(--color-azure-500)',
          100: 'var(--color-azure-100)',
          50: 'var(--color-azure-50)',
        },
        sky: { 300: '#85c5ff' },
        cloud: '#e8edf5',
        paper: 'var(--color-paper)',
        canvas: 'var(--color-canvas)',
        panel: 'var(--color-panel)',
        line: {
          DEFAULT: 'var(--color-line)',
          strong: 'var(--color-line-strong)',
        },
        ink: 'var(--color-ink)',
        muted: 'var(--color-muted)',
        faint: 'var(--color-faint)',
        ok: { DEFAULT: 'var(--color-ok)', soft: 'var(--color-ok-soft)' },
        warn: { DEFAULT: 'var(--color-warn)', soft: 'var(--color-warn-soft)' },
        danger: { DEFAULT: 'var(--color-danger)', soft: 'var(--color-danger-soft)' },
        info: '#0646b3',
      },
      borderRadius: {
        panel: 'var(--radius-panel)',
        control: 'var(--radius-control)',
        tile: 'var(--radius-tile)',
        chip: 'var(--radius-chip)',
      },
      boxShadow: {
        xs: 'var(--shadow-xs)',
        sm: 'var(--shadow-sm)',
        panel: 'var(--shadow-panel)',
        'panel-hover': 'var(--shadow-panel-hover)',
        menu: 'var(--shadow-menu)',
        topbar: 'var(--shadow-topbar)',
        btn: 'var(--shadow-btn)',
      },
      maxWidth: {
        stage: '1440px',
      },
    },
  },
  plugins: [],
}
