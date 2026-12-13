import { api } from './api'

const KEY = 'cbt_college_id'

export function getTenantId() {
  return localStorage.getItem(KEY) || ''
}

export function setTenantId(id) {
  if (id) localStorage.setItem(KEY, id)
  else localStorage.removeItem(KEY)
}

export function clearTenantId() {
  localStorage.removeItem(KEY)
}

/**
 * Keep localStorage tenant id aligned with the live database.
 * Clears stale IDs left over from migrate:fresh / reseed.
 */
export async function syncTenantId(user) {
  const stored = getTenantId()

  try {
    const membershipIds = (user?.colleges || [])
      .map((c) => c.college_id)
      .filter(Boolean)

    if (membershipIds.length) {
      if (stored && membershipIds.includes(stored)) return stored
      const next = membershipIds[0]
      setTenantId(next)
      return next
    }

    // Platform admins may have no memberships — validate against college list.
    if (user?.is_platform_admin) {
      const payload = await api.colleges({ options: 1 })
      const ids = (payload.data || []).map((c) => c.id)
      if (stored && ids.includes(stored)) return stored
      if (ids[0]) {
        setTenantId(ids[0])
        return ids[0]
      }
    }
  } catch {
    // Fall through and clear if we cannot verify.
  }

  if (stored) clearTenantId()
  return ''
}

export function isMissingCollegeError(error) {
  const message = String(error?.message || '')
  return (
    error?.status === 404 ||
    /No query results for model \[App\\Models\\College\]/i.test(message) ||
    /College not found/i.test(message)
  )
}
