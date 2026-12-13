<script setup>
import { computed, getCurrentInstance, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  Check,
  ChevronLeft,
  ChevronRight,
  Copy,
  FileDown,
  FileSpreadsheet,
  FileText,
  Minus,
  Plus,
  Printer,
} from 'lucide-vue-next'
import ListToolbar from './ListToolbar.vue'
import PanelCard from './PanelCard.vue'

const PAGE_SIZE_KEY = 'cbt_dt_per_page'
const DEFAULT_PAGE_SIZES = [10, 15, 25, 50, 100]

function readStoredPageSize(fallback) {
  if (typeof localStorage === 'undefined') return fallback
  const n = Number(localStorage.getItem(PAGE_SIZE_KEY))
  return DEFAULT_PAGE_SIZES.includes(n) ? n : fallback
}

const props = defineProps({
  title: { type: String, required: true },
  hint: { type: String, default: '' },
  filename: { type: String, default: 'export' },
  columns: { type: Array, required: true },
  rows: { type: Array, default: () => [] },
  loading: { type: Boolean, default: false },
  q: { type: String, default: '' },
  filters: { type: Object, default: () => ({}) },
  selects: { type: Array, default: () => [] },
  searchPlaceholder: { type: String, default: 'Search…' },
  showSearch: { type: Boolean, default: true },
  emptyTitle: { type: String, default: 'No records' },
  emptyDescription: { type: String, default: 'Nothing to show yet.' },
  rowKey: { type: [String, Function], default: 'id' },
  exportable: { type: Boolean, default: true },
  responsive: { type: Boolean, default: true },
  primaryCount: { type: Number, default: 2 },
  compactMaxWidth: { type: Number, default: 767 },
  /** Client-side paging when serverMeta is null */
  paginate: { type: Boolean, default: true },
  pageSize: { type: Number, default: 15 },
  pageSizeOptions: { type: Array, default: () => [10, 15, 25, 50, 100] },
  /**
   * Server pagination meta from the API.
   * When set, rows are not sliced locally; page/size changes are emitted.
   */
  serverMeta: {
    type: Object,
    default: null,
  },
  /**
   * client = DataTable filters all column values locally
   * server = emit @search only (parent/API filters)
   * auto = client when no serverMeta, otherwise server
   */
  searchMode: {
    type: String,
    default: 'auto',
    validator: (v) => ['auto', 'client', 'server'].includes(v),
  },
  /**
   * When true, rows are clickable. Also auto-enabled when the parent listens for `row-click`.
   * Interactive controls inside the row are ignored.
   */
  rowClickable: { type: Boolean, default: false },
})

const emit = defineEmits(['search', 'filter', 'page-change', 'per-page-change', 'update:pageSize', 'row-click'])

const exportNotice = ref('')
const compact = ref(false)
const expanded = ref(new Set())
const clientPage = ref(1)
const searchQuery = ref(props.q || '')
const internalPageSize = ref(readStoredPageSize(props.pageSize))
let noticeTimer
let mediaQuery

const instance = getCurrentInstance()
const rowsAreClickable = computed(() => {
  if (props.rowClickable) return true
  const vnodeProps = instance?.vnode?.props || {}
  return typeof vnodeProps.onRowClick === 'function'
})

const isServer = computed(() => !!props.serverMeta)

const useClientSearch = computed(() => {
  if (props.searchMode === 'client') return true
  if (props.searchMode === 'server') return false
  return !isServer.value
})

const activePageSize = computed(() => {
  if (isServer.value) {
    return Number(props.serverMeta?.per_page) || internalPageSize.value
  }
  return internalPageSize.value
})

const searchColumns = computed(() =>
  props.columns.map((col) => ({
    key: col.key,
    value: (row) => {
      if (typeof col.exportValue === 'function') return col.exportValue(row)
      if (typeof col.value === 'function') return col.value(row)
      return row?.[col.key]
    },
  })),
)

function rowSearchText(row) {
  return searchColumns.value
    .map((col) => {
      const raw = col.value(row)
      if (raw == null) return ''
      if (Array.isArray(raw)) return raw.map((item) => String(item ?? '')).join(' ')
      if (typeof raw === 'object') {
        try {
          return JSON.stringify(raw)
        } catch {
          return String(raw)
        }
      }
      return String(raw)
    })
    .join(' ')
    .toLowerCase()
}

function rowMatchesSearch(row, q) {
  if (!q) return true
  return rowSearchText(row).includes(q)
}

const filteredRows = computed(() => {
  if (!useClientSearch.value) return props.rows
  const q = searchQuery.value.trim().toLowerCase()
  if (!q) return props.rows
  return props.rows.filter((row) => rowMatchesSearch(row, q))
})

const totalRows = computed(() => {
  if (isServer.value && !useClientSearch.value) return Number(props.serverMeta?.total) || 0
  return filteredRows.value.length
})

const lastPage = computed(() => {
  if (isServer.value && !useClientSearch.value) {
    return Math.max(1, Number(props.serverMeta?.last_page) || 1)
  }
  return Math.max(1, Math.ceil(totalRows.value / activePageSize.value) || 1)
})

const currentPage = computed(() => {
  if (isServer.value && !useClientSearch.value) {
    return Math.max(1, Number(props.serverMeta?.current_page) || 1)
  }
  return Math.min(clientPage.value, lastPage.value)
})

const pageFrom = computed(() => {
  if (isServer.value && !useClientSearch.value) return props.serverMeta?.from ?? null
  if (!totalRows.value) return null
  return (currentPage.value - 1) * activePageSize.value + 1
})

const pageTo = computed(() => {
  if (isServer.value && !useClientSearch.value) return props.serverMeta?.to ?? null
  if (!totalRows.value) return null
  return Math.min(currentPage.value * activePageSize.value, totalRows.value)
})

const pagedRows = computed(() => {
  if (isServer.value && !useClientSearch.value) return props.rows
  if (!props.paginate) return filteredRows.value
  const start = (currentPage.value - 1) * activePageSize.value
  return filteredRows.value.slice(start, start + activePageSize.value)
})

const showPager = computed(
  () => props.paginate && (totalRows.value > 0 || isServer.value) && (totalRows.value > 0 || props.loading),
)

const pageNumbers = computed(() => {
  const last = lastPage.value
  const current = currentPage.value
  const window = 5
  let start = Math.max(1, current - Math.floor(window / 2))
  let end = Math.min(last, start + window - 1)
  start = Math.max(1, end - window + 1)
  return Array.from({ length: end - start + 1 }, (_, i) => start + i)
})

const exportColumns = computed(() =>
  props.columns
    .filter((col) => col.export !== false)
    .map((col) => ({
      key: col.key,
      label: col.exportLabel || col.label,
      value: (row) => {
        if (typeof col.exportValue === 'function') return col.exportValue(row)
        if (typeof col.value === 'function') return col.value(row)
        return row?.[col.key]
      },
    })),
)

const hasExplicitPrimary = computed(() => props.columns.some((col) => col.primary === true))

const primaryColumns = computed(() =>
  props.columns.filter((col, index) => isPrimaryColumn(col, index)),
)

const secondaryColumns = computed(() =>
  props.columns.filter((col, index) => !isPrimaryColumn(col, index)),
)

const visibleColumns = computed(() =>
  props.responsive && compact.value ? primaryColumns.value : props.columns,
)

const showExpandControl = computed(
  () => props.responsive && compact.value && secondaryColumns.value.length > 0,
)

function isPrimaryColumn(col, index) {
  if (col.primary === true) return true
  if (col.primary === false) return false
  if (hasExplicitPrimary.value) return false
  return index < Math.max(1, props.primaryCount)
}

function rowId(row, index) {
  if (typeof props.rowKey === 'function') return props.rowKey(row, index)
  return row?.[props.rowKey] ?? index
}

function cellText(col, row) {
  if (typeof col.value === 'function') return col.value(row)
  return row?.[col.key]
}

function isExpanded(id) {
  return expanded.value.has(String(id))
}

function toggleRow(id) {
  const key = String(id)
  const next = new Set(expanded.value)
  if (next.has(key)) next.delete(key)
  else next.add(key)
  expanded.value = next
}

function syncCompact() {
  if (!props.responsive || !mediaQuery) {
    compact.value = false
    return
  }
  compact.value = mediaQuery.matches
  if (!compact.value) expanded.value = new Set()
}

function goToPage(next) {
  const target = Number(next)
  if (!Number.isFinite(target) || target < 1 || target > lastPage.value || target === currentPage.value) {
    return
  }
  expanded.value = new Set()
  if (isServer.value) {
    emit('page-change', target)
    return
  }
  clientPage.value = target
}

function setPageSize(value) {
  const size = Number(value)
  if (!props.pageSizeOptions.includes(size) || size === activePageSize.value) return
  internalPageSize.value = size
  try {
    localStorage.setItem(PAGE_SIZE_KEY, String(size))
  } catch {
    /* ignore */
  }
  emit('update:pageSize', size)
  expanded.value = new Set()
  if (isServer.value) {
    emit('per-page-change', size)
    return
  }
  clientPage.value = 1
}

onMounted(() => {
  if (typeof window === 'undefined') return
  mediaQuery = window.matchMedia(`(max-width: ${props.compactMaxWidth}px)`)
  syncCompact()
  mediaQuery.addEventListener('change', syncCompact)
})

onBeforeUnmount(() => {
  mediaQuery?.removeEventListener('change', syncCompact)
  window.clearTimeout(noticeTimer)
})

watch(
  () => props.rows,
  () => {
    expanded.value = new Set()
    if (useClientSearch.value && clientPage.value > lastPage.value) {
      clientPage.value = lastPage.value
    }
  },
)

watch(
  () => props.q,
  (value) => {
    const next = value || ''
    if (next === searchQuery.value) return
    searchQuery.value = next
    if (useClientSearch.value) clientPage.value = 1
  },
)

watch(
  () => props.pageSize,
  (value) => {
    if (!isServer.value && Number(value) && Number(value) !== internalPageSize.value) {
      internalPageSize.value = Number(value)
    }
  },
)

function flash(message) {
  exportNotice.value = message
  window.clearTimeout(noticeTimer)
  noticeTimer = window.setTimeout(() => {
    exportNotice.value = ''
  }, 2200)
}

async function runExport(kind) {
  if (!props.rows.length) {
    flash('Nothing to export')
    return
  }
  try {
    const {
      copyTable,
      exportCsv,
      exportExcel,
      exportPdf,
      printTable,
    } = await import('../lib/tableExport')

    const exportRows = useClientSearch.value ? filteredRows.value : props.rows
    if (!exportRows.length) {
      flash('Nothing to export')
      return
    }
    if (kind === 'csv') {
      exportCsv(props.filename, exportColumns.value, exportRows)
      flash('CSV downloaded')
    } else if (kind === 'excel') {
      exportExcel(props.filename, exportColumns.value, exportRows, props.title)
      flash('Excel downloaded')
    } else if (kind === 'pdf') {
      exportPdf(props.filename, exportColumns.value, exportRows, props.title)
      flash('PDF downloaded')
    } else if (kind === 'copy') {
      await copyTable(exportColumns.value, exportRows)
      flash('Copied to clipboard')
    } else if (kind === 'print') {
      printTable(exportColumns.value, exportRows, props.title)
      flash('Print dialog opened')
    }
  } catch (e) {
    flash(e.message || 'Export failed')
  }
}

function onSearch(value) {
  searchQuery.value = value
  if (useClientSearch.value) clientPage.value = 1
  expanded.value = new Set()
  emit('search', value)
}

function onFilter(key, value) {
  if (useClientSearch.value) clientPage.value = 1
  emit('filter', key, value)
}

function onRowClick(event, row, index) {
  if (!rowsAreClickable.value) return
  const target = event.target
  if (!(target instanceof Element)) return
  if (target.closest('button, a, input, select, textarea, label, [role="menuitem"], .row-actions, .dt-expand-btn')) {
    return
  }
  emit('row-click', row, index)
}

function detailSpan(hasLeading) {
  return visibleColumns.value.length + (showExpandControl.value ? 1 : 0) + (hasLeading ? 1 : 0)
}
</script>

<template>
  <PanelCard :title="title" :hint="hint">
    <template v-if="$slots.actions" #actions>
      <slot name="actions" />
    </template>

    <div class="dt-toolbar">
      <ListToolbar
        v-if="showSearch || selects.length"
        class="dt-search"
        :q="searchQuery"
        :filters="filters"
        :selects="selects"
        :placeholder="searchPlaceholder"
        @search="onSearch"
        @filter="onFilter"
      />

      <div v-if="exportable" class="dt-exports" role="group" aria-label="Export table">
        <button type="button" class="dt-export-btn" :disabled="loading || !rows.length" @click="runExport('copy')">
          <Copy :size="13" /> Copy
        </button>
        <button type="button" class="dt-export-btn" :disabled="loading || !rows.length" @click="runExport('csv')">
          <FileText :size="13" /> CSV
        </button>
        <button type="button" class="dt-export-btn" :disabled="loading || !rows.length" @click="runExport('excel')">
          <FileSpreadsheet :size="13" /> Excel
        </button>
        <button type="button" class="dt-export-btn" :disabled="loading || !rows.length" @click="runExport('pdf')">
          <FileDown :size="13" /> PDF
        </button>
        <button type="button" class="dt-export-btn" :disabled="loading || !rows.length" @click="runExport('print')">
          <Printer :size="13" /> Print
        </button>
        <span v-if="exportNotice" class="dt-export-notice">
          <Check :size="12" /> {{ exportNotice }}
        </span>
      </div>
    </div>

    <div v-if="loading" class="px-5 py-8 text-[13px] text-muted">Loading…</div>

    <div
      v-else-if="pagedRows.length"
      class="dt-scroll"
      :class="{ 'dt-scroll-compact': showExpandControl }"
    >
      <table class="dt-table" :class="{ 'dt-table-compact': showExpandControl }">
        <thead>
          <tr>
            <th v-if="showExpandControl" class="dt-th dt-th-expand">
              <span class="sr-only">Expand</span>
            </th>
            <th v-if="$slots.leading" class="dt-th dt-th-lead">
              <slot name="leading-header" />
            </th>
            <th
              v-for="col in visibleColumns"
              :key="col.key"
              class="dt-th"
              :class="col.headerClass"
            >
              {{ col.label }}
            </th>
          </tr>
        </thead>
        <tbody>
          <template v-for="(row, index) in pagedRows" :key="rowId(row, index)">
            <tr
              class="dt-row"
              :class="{
                'dt-row-open': showExpandControl && isExpanded(rowId(row, index)),
                'dt-row-clickable': rowsAreClickable,
              }"
              @click="onRowClick($event, row, index)"
            >
              <td v-if="showExpandControl" class="dt-td dt-td-expand">
                <button
                  type="button"
                  class="dt-expand-btn"
                  :aria-expanded="isExpanded(rowId(row, index))"
                  :aria-label="isExpanded(rowId(row, index)) ? 'Collapse row' : 'Expand row'"
                  @click="toggleRow(rowId(row, index))"
                >
                  <Minus v-if="isExpanded(rowId(row, index))" :size="12" stroke-width="2.5" />
                  <Plus v-else :size="12" stroke-width="2.5" />
                </button>
              </td>
              <td v-if="$slots.leading" class="dt-td dt-td-lead">
                <slot name="leading" :row="row" :index="index" />
              </td>
              <td
                v-for="col in visibleColumns"
                :key="col.key"
                class="dt-td"
                :class="col.class"
              >
                <slot :name="`cell-${col.key}`" :row="row" :column="col" :index="index">
                  {{ cellText(col, row) }}
                </slot>
              </td>
            </tr>

            <tr
              v-if="showExpandControl && isExpanded(rowId(row, index))"
              class="dt-detail-row"
            >
              <td :colspan="detailSpan(!!$slots.leading)" class="dt-detail-cell">
                <dl class="dt-detail-grid">
                  <div
                    v-for="col in secondaryColumns"
                    :key="col.key"
                    class="dt-detail-item"
                  >
                    <dt class="dt-detail-label">{{ col.label }}</dt>
                    <dd class="dt-detail-value" :class="col.class">
                      <slot :name="`cell-${col.key}`" :row="row" :column="col" :index="index">
                        {{ cellText(col, row) }}
                      </slot>
                    </dd>
                  </div>
                </dl>
              </td>
            </tr>
          </template>
        </tbody>
      </table>
    </div>

    <div v-else class="px-5 py-10 text-center">
      <p class="text-[14px] font-semibold text-ink">
        {{ searchQuery.trim() ? 'No matching records' : emptyTitle }}
      </p>
      <p class="mt-1 text-[13px] text-muted">
        {{ searchQuery.trim() ? 'Try another search term or clear the search box.' : emptyDescription }}
      </p>
    </div>

    <div v-if="showPager && totalRows > 0" class="dt-pager">
      <div class="dt-pager-meta">
        <span>
          Showing <b>{{ pageFrom }}–{{ pageTo }}</b> of <b>{{ totalRows }}</b>
        </span>
        <label class="dt-page-size">
          <span>Rows</span>
          <select v-select2
            class="control dt-page-size-select"
            :value="activePageSize"
            aria-label="Rows per page"
            :disabled="loading"
            @change="setPageSize($event.target.value)"
          >
            <option v-for="size in pageSizeOptions" :key="size" :value="size">
              {{ size }}
            </option>
          </select>
        </label>
      </div>
      <div class="dt-pager-nav">
        <button
          type="button"
          class="btn btn-sm btn-secondary"
          :disabled="currentPage <= 1 || loading"
          aria-label="Previous page"
          @click="goToPage(currentPage - 1)"
        >
          <ChevronLeft :size="14" />
        </button>
        <button
          v-for="n in pageNumbers"
          :key="n"
          type="button"
          class="btn btn-sm min-w-9"
          :class="n === currentPage ? 'btn-primary' : 'btn-secondary'"
          :disabled="loading"
          @click="goToPage(n)"
        >
          {{ n }}
        </button>
        <button
          type="button"
          class="btn btn-sm btn-secondary"
          :disabled="currentPage >= lastPage || loading"
          aria-label="Next page"
          @click="goToPage(currentPage + 1)"
        >
          <ChevronRight :size="14" />
        </button>
      </div>
    </div>

    <div v-if="$slots.footer" class="border-t border-line">
      <slot name="footer" />
    </div>
  </PanelCard>
</template>
