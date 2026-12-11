import $ from 'jquery'
import select2 from 'select2'
import { nextTick } from 'vue'

window.$ = window.jQuery = $
if (!$.fn.select2) {
  select2($)
}

function optionFingerprint(el) {
  return Array.from(el.options)
    .map((o) => `${o.value}::${o.textContent.trim()}`)
    .join('|')
}

function readNativeValue(el) {
  if (el.multiple) {
    return Array.from(el.selectedOptions).map((o) => o.value)
  }
  return el.value ?? ''
}

function valuesEqual(el, left, right) {
  if (el.multiple) {
    return JSON.stringify(left || []) === JSON.stringify(right || [])
  }
  return String(left ?? '') === String(right ?? '')
}

function resolveDropdownParent(el, extra) {
  if (extra.dropdownParent) return $(extra.dropdownParent)
  // Prefer the modal dialog when present so menus aren't trapped/clipped.
  // Fall back to body (with high z-index CSS) for stacking above the scrim.
  const modal = el.closest('.modal-dialog')
  return modal ? $(modal) : $(document.body)
}

function readSettings(el, binding) {
  const extra = binding?.value && typeof binding.value === 'object' ? { ...binding.value } : {}
  const blank = el.querySelector('option[value=""]')
  const placeholder =
    extra.placeholder ||
    el.getAttribute('placeholder') ||
    el.getAttribute('data-placeholder') ||
    blank?.textContent?.trim() ||
    'Select…'

  const compact =
    extra.compact ||
    el.classList.contains('dt-page-size-select') ||
    el.closest('.list-toolbar') != null ||
    el.closest('.dt-page-size') != null

  const { dropdownParent: _ignored, ...rest } = extra

  return {
    width: '100%',
    dropdownParent: resolveDropdownParent(el, extra),
    minimumResultsForSearch: rest.minimumResultsForSearch ?? (compact ? Infinity : 6),
    ...rest,
    placeholder,
    allowClear: rest.allowClear ?? Boolean(blank),
    containerCssClass: [rest.containerCssClass, compact ? 'select2-compact' : '']
      .filter(Boolean)
      .join(' '),
  }
}

function syncDisabled($el, el) {
  $el.prop('disabled', Boolean(el.disabled || el.hasAttribute('disabled')))
}

function blockNativeOpen(el) {
  if (el.dataset.select2NativeBlocked === '1') return
  el.dataset.select2NativeBlocked = '1'
  const block = (event) => {
    if (el.dataset.select2Enhanced === '1') {
      event.preventDefault()
      event.stopPropagation()
    }
  }
  el.addEventListener('mousedown', block, true)
  el.addEventListener('click', block, true)
  el.addEventListener(
    'keydown',
    (event) => {
      if (el.dataset.select2Enhanced !== '1') return
      if (event.key === ' ' || event.key === 'Enter' || event.key === 'ArrowDown') {
        event.preventDefault()
      }
    },
    true,
  )
}

function notifyVue(el) {
  // Vue select v-model listens for native `change`.
  el.dispatchEvent(new Event('change', { bubbles: true }))
}

function applySelect2Value($el, el, value) {
  const next = el.multiple ? value || [] : value ?? ''
  $el.val(next)
  // Full `change` refreshes the visible selection label; `change.select2` alone
  // can leave the closed control stuck on the placeholder inside modals.
  $el.trigger('change')
}

function bindSelect2Events($el, el) {
  $el.off('.select2vue')

  $el.on('select2:select.select2vue', (event) => {
    const data = event.params?.data
    if (!el.multiple && data) {
      const value =
        data.element instanceof HTMLOptionElement
          ? data.element.value
          : data.id !== undefined && data.id !== null
            ? String(data.id)
            : $el.val()
      el.value = value ?? ''
    }
    // Defer so Select2 finishes committing, then tell Vue and re-paint the
    // closed control (modal re-renders can leave it stuck on the placeholder).
    queueMicrotask(() => {
      notifyVue(el)
      requestAnimationFrame(() => {
        if (!$el.data('select2')) return
        el.dataset.select2Syncing = '1'
        applySelect2Value($el, el, readNativeValue(el))
        el.dataset.select2Syncing = '0'
      })
    })
  })

  $el.on('select2:clear.select2vue select2:unselect.select2vue', () => {
    if (!el.multiple) el.value = ''
    queueMicrotask(() => {
      notifyVue(el)
      requestAnimationFrame(() => {
        if (!$el.data('select2')) return
        el.dataset.select2Syncing = '1'
        applySelect2Value($el, el, readNativeValue(el))
        el.dataset.select2Syncing = '0'
      })
    })
  })
}

function initSelect2(el, binding) {
  const $el = $(el)
  if ($el.data('select2')) return

  blockNativeOpen(el)
  $el.select2(readSettings(el, binding))
  el.dataset.select2Enhanced = '1'
  el.dataset.select2Options = optionFingerprint(el)
  el.setAttribute('tabindex', '-1')
  el.setAttribute('aria-hidden', 'true')

  bindSelect2Events($el, el)
  syncDisabled($el, el)

  // Paint the current v-model value into the Select2 control.
  el.dataset.select2Syncing = '1'
  applySelect2Value($el, el, readNativeValue(el))
  el.dataset.select2Syncing = '0'
}

function destroySelect2(el) {
  const $el = $(el)
  if (!$el.data('select2')) return
  $el.off('.select2vue')
  try {
    $el.select2('destroy')
  } catch {
    // already destroyed
  }
  delete el.dataset.select2Enhanced
  delete el.dataset.select2Syncing
}

function refreshSelect2(el, binding) {
  const value = readNativeValue(el)
  destroySelect2(el)
  initSelect2(el, binding)
  el.dataset.select2Syncing = '1'
  applySelect2Value($(el), el, value)
  el.dataset.select2Syncing = '0'
}

function syncFromVue(el, binding) {
  const $el = $(el)
  if (!$el.data('select2')) {
    initSelect2(el, binding)
    return
  }

  syncDisabled($el, el)

  const fingerprint = optionFingerprint(el)
  if (el.dataset.select2Options !== fingerprint) {
    el.dataset.select2Options = fingerprint
    refreshSelect2(el, binding)
    return
  }

  // Don't fight the user while the menu is open.
  let open = false
  try {
    open = Boolean($el.select2('isOpen'))
  } catch {
    open = false
  }
  if (open) return

  const current = $el.val()
  const native = readNativeValue(el)
  if (!valuesEqual(el, current, native)) {
    el.dataset.select2Syncing = '1'
    applySelect2Value($el, el, native)
    el.dataset.select2Syncing = '0'
  }
}

export const select2Directive = {
  mounted(el, binding) {
    if (el.tagName !== 'SELECT') return
    // Wait a tick so modal v-if content + v-model selected attrs are committed.
    nextTick(() => initSelect2(el, binding))
  },
  updated(el, binding) {
    if (el.tagName !== 'SELECT') return
    nextTick(() => syncFromVue(el, binding))
  },
  unmounted(el) {
    destroySelect2(el)
  },
}

export default select2Directive
