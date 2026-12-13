const API_BASE = import.meta.env.VITE_API_BASE || '/api/v1'

function authHeaders(extra = {}) {
  const token = localStorage.getItem('cbt_token')
  const collegeId = localStorage.getItem('cbt_college_id')
  return {
    Accept: 'application/json',
    'Content-Type': 'application/json',
    ...(token ? { Authorization: `Bearer ${token}` } : {}),
    ...(collegeId ? { 'X-College-Id': collegeId } : {}),
    ...extra,
  }
}

async function request(path, options = {}) {
  const response = await fetch(`${API_BASE}${path}`, {
    ...options,
    headers: authHeaders(options.headers || {}),
  })

  const payload = await response.json().catch(() => ({}))
  if (!response.ok) {
    const message =
      payload?.error?.message ||
      payload?.message ||
      (payload?.errors ? Object.values(payload.errors).flat().join(' ') : null) ||
      `Request failed (${response.status})`

    // Stale tenant id after migrate:fresh / reseed
    if (
      response.status === 404 &&
      (/College not found/i.test(message) ||
        /No query results for model \[App\\Models\\College\]/i.test(message))
    ) {
      localStorage.removeItem('cbt_college_id')
    }

    const error = new Error(
      response.status === 404 && /College/i.test(message)
        ? 'Selected college no longer exists. Pick a college from Colleges again.'
        : message,
    )
    error.status = response.status
    error.payload = payload
    throw error
  }
  return payload
}

export const api = {
  login: (email, password) =>
    request('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email, password }),
    }),
  me: () => request('/auth/me'),
  logout: () => request('/auth/logout', { method: 'POST' }),
  colleges: (params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges${qs ? `?${qs}` : ''}`)
  },
  college: (collegeId) => request(`/colleges/${collegeId}`),
  createCollege: (body) =>
    request('/colleges', { method: 'POST', body: JSON.stringify(body) }),
  updateCollege: (collegeId, body) =>
    request(`/colleges/${collegeId}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  applyInstitution: (body) =>
    request('/public/institution-applications', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  provisionCollegeExamVenue: (collegeId) =>
    request(`/colleges/${collegeId}/provision-exam-venue`, { method: 'POST' }),
  collegeUsers: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/users${qs ? `?${qs}` : ''}`)
  },
  createCollegeUser: (collegeId, body) =>
    request(`/colleges/${collegeId}/users`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  roles: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/roles${qs ? `?${qs}` : ''}`)
  },
  roleAssignments: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/role-assignments${qs ? `?${qs}` : ''}`)
  },
  createRole: (collegeId, body) =>
    request(`/colleges/${collegeId}/roles`, { method: 'POST', body: JSON.stringify(body) }),
  updateRole: (collegeId, roleId, body) =>
    request(`/colleges/${collegeId}/roles/${roleId}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  permissions: (params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/permissions${qs ? `?${qs}` : ''}`)
  },
  auditLogs: (collegeId) => request(`/colleges/${collegeId}/audit-logs`),

  academic: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/academic${qs ? `?${qs}` : ''}`)
  },
  academicEntity: (collegeId, entity, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/academic/${entity}${qs ? `?${qs}` : ''}`)
  },
  createFaculty: (collegeId, body) =>
    request(`/colleges/${collegeId}/faculties`, { method: 'POST', body: JSON.stringify(body) }),
  updateFaculty: (collegeId, id, body) =>
    request(`/colleges/${collegeId}/faculties/${id}`, { method: 'PATCH', body: JSON.stringify(body) }),
  deleteFaculty: (collegeId, id) =>
    request(`/colleges/${collegeId}/faculties/${id}`, { method: 'DELETE' }),
  createDepartment: (collegeId, body) =>
    request(`/colleges/${collegeId}/departments`, { method: 'POST', body: JSON.stringify(body) }),
  updateDepartment: (collegeId, id, body) =>
    request(`/colleges/${collegeId}/departments/${id}`, { method: 'PATCH', body: JSON.stringify(body) }),
  deleteDepartment: (collegeId, id) =>
    request(`/colleges/${collegeId}/departments/${id}`, { method: 'DELETE' }),
  createProgramme: (collegeId, body) =>
    request(`/colleges/${collegeId}/programmes`, { method: 'POST', body: JSON.stringify(body) }),
  updateProgramme: (collegeId, id, body) =>
    request(`/colleges/${collegeId}/programmes/${id}`, { method: 'PATCH', body: JSON.stringify(body) }),
  deleteProgramme: (collegeId, id) =>
    request(`/colleges/${collegeId}/programmes/${id}`, { method: 'DELETE' }),
  createSession: (collegeId, body) =>
    request(`/colleges/${collegeId}/sessions`, { method: 'POST', body: JSON.stringify(body) }),
  updateSession: (collegeId, id, body) =>
    request(`/colleges/${collegeId}/sessions/${id}`, { method: 'PATCH', body: JSON.stringify(body) }),
  deleteSession: (collegeId, id) =>
    request(`/colleges/${collegeId}/sessions/${id}`, { method: 'DELETE' }),
  createSemester: (collegeId, body) =>
    request(`/colleges/${collegeId}/semesters`, { method: 'POST', body: JSON.stringify(body) }),
  updateSemester: (collegeId, id, body) =>
    request(`/colleges/${collegeId}/semesters/${id}`, { method: 'PATCH', body: JSON.stringify(body) }),
  deleteSemester: (collegeId, id) =>
    request(`/colleges/${collegeId}/semesters/${id}`, { method: 'DELETE' }),
  createLevel: (collegeId, body) =>
    request(`/colleges/${collegeId}/levels`, { method: 'POST', body: JSON.stringify(body) }),
  updateLevel: (collegeId, id, body) =>
    request(`/colleges/${collegeId}/levels/${id}`, { method: 'PATCH', body: JSON.stringify(body) }),
  deleteLevel: (collegeId, id) =>
    request(`/colleges/${collegeId}/levels/${id}`, { method: 'DELETE' }),
  createCourse: (collegeId, body) =>
    request(`/colleges/${collegeId}/courses`, { method: 'POST', body: JSON.stringify(body) }),
  updateCourse: (collegeId, id, body) =>
    request(`/colleges/${collegeId}/courses/${id}`, { method: 'PATCH', body: JSON.stringify(body) }),
  deleteCourse: (collegeId, id) =>
    request(`/colleges/${collegeId}/courses/${id}`, { method: 'DELETE' }),

  candidates: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/candidates${qs ? `?${qs}` : ''}`)
  },
  createCandidate: (collegeId, body) =>
    request(`/colleges/${collegeId}/candidates`, { method: 'POST', body: JSON.stringify(body) }),
  updateCandidate: (collegeId, candidateId, body) =>
    request(`/colleges/${collegeId}/candidates/${candidateId}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  deleteCandidate: (collegeId, candidateId) =>
    request(`/colleges/${collegeId}/candidates/${candidateId}`, { method: 'DELETE' }),
  exportCandidates: async (collegeId, params = {}) => {
    const token = localStorage.getItem('cbt_token')
    const collegeHeader = localStorage.getItem('cbt_college_id')
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    const response = await fetch(
      `${API_BASE}/colleges/${collegeId}/candidates/export${qs ? `?${qs}` : ''}`,
      {
        headers: {
          Accept: 'text/csv',
          ...(token ? { Authorization: `Bearer ${token}` } : {}),
          ...(collegeHeader ? { 'X-College-Id': collegeHeader } : {}),
        },
      },
    )
    if (!response.ok) {
      const payload = await response.json().catch(() => ({}))
      throw new Error(payload?.error?.message || payload?.message || 'Export failed')
    }
    const blob = await response.blob()
    const disposition = response.headers.get('Content-Disposition') || ''
    const match = disposition.match(/filename="?([^"]+)"?/i)
    return { blob, filename: match?.[1] || `candidates-${collegeId}.csv` }
  },
  candidateImportTemplate: async (collegeId) => {
    const token = localStorage.getItem('cbt_token')
    const collegeHeader = localStorage.getItem('cbt_college_id')
    const response = await fetch(`${API_BASE}/colleges/${collegeId}/candidates/import-template`, {
      headers: {
        Accept: 'text/csv',
        ...(token ? { Authorization: `Bearer ${token}` } : {}),
        ...(collegeHeader ? { 'X-College-Id': collegeHeader } : {}),
      },
    })
    if (!response.ok) {
      const payload = await response.json().catch(() => ({}))
      throw new Error(payload?.error?.message || payload?.message || 'Template download failed')
    }
    const blob = await response.blob()
    return { blob, filename: 'candidate-import-template.csv' }
  },
  importCandidates: async (collegeId, formData) => {
    const token = localStorage.getItem('cbt_token')
    const collegeHeader = localStorage.getItem('cbt_college_id')
    const response = await fetch(`${API_BASE}/colleges/${collegeId}/candidates/import`, {
      method: 'POST',
      headers: {
        Accept: 'application/json',
        ...(token ? { Authorization: `Bearer ${token}` } : {}),
        ...(collegeHeader ? { 'X-College-Id': collegeHeader } : {}),
      },
      body: formData,
    })
    const payload = await response.json().catch(() => ({}))
    if (!response.ok) {
      throw new Error(payload?.error?.message || payload?.message || 'Import failed')
    }
    return payload
  },
  registrations: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/registrations${qs ? `?${qs}` : ''}`)
  },
  createRegistration: (collegeId, body) =>
    request(`/colleges/${collegeId}/registrations`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  bulkRegister: (collegeId, body) =>
    request(`/colleges/${collegeId}/registrations/bulk`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  /** @deprecated Use bulkRegister */
  bulkRegisterCourse: (collegeId, body) =>
    request(`/colleges/${collegeId}/registrations/bulk`, {
      method: 'POST',
      body: JSON.stringify({ mode: 'course', ...body }),
    }),
  updateRegistration: (collegeId, registrationId, body) =>
    request(`/colleges/${collegeId}/registrations/${registrationId}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  lecturerAssignments: (collegeId) => request(`/colleges/${collegeId}/lecturer-assignments`),
  createLecturerAssignment: (collegeId, body) =>
    request(`/colleges/${collegeId}/lecturer-assignments`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  eligibility: (collegeId, params) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/eligibility?${qs}`)
  },

  questionBanks: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/question-banks${qs ? `?${qs}` : ''}`)
  },
  questionTopics: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/question-topics${qs ? `?${qs}` : ''}`)
  },
  createQuestionBank: (collegeId, body) =>
    request(`/colleges/${collegeId}/question-banks`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  updateQuestionBank: (collegeId, bankId, body) =>
    request(`/colleges/${collegeId}/question-banks/${bankId}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  deleteQuestionBank: (collegeId, bankId) =>
    request(`/colleges/${collegeId}/question-banks/${bankId}`, { method: 'DELETE' }),
  createQuestionTopic: (collegeId, body) =>
    request(`/colleges/${collegeId}/question-topics`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  updateQuestionTopic: (collegeId, topicId, body) =>
    request(`/colleges/${collegeId}/question-topics/${topicId}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  deleteQuestionTopic: (collegeId, topicId) =>
    request(`/colleges/${collegeId}/question-topics/${topicId}`, { method: 'DELETE' }),
  questions: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/questions${qs ? `?${qs}` : ''}`)
  },
  question: (collegeId, questionId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/questions/${questionId}${qs ? `?${qs}` : ''}`)
  },
  createQuestion: (collegeId, body) =>
    request(`/colleges/${collegeId}/questions`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  updateQuestion: (collegeId, questionId, body) =>
    request(`/colleges/${collegeId}/questions/${questionId}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  uploadQuestionMedia: async (collegeId, questionId, formData) => {
    const token = localStorage.getItem('cbt_token')
    const collegeHeader = localStorage.getItem('cbt_college_id')
    const response = await fetch(`${API_BASE}/colleges/${collegeId}/questions/${questionId}/media`, {
      method: 'POST',
      headers: {
        Accept: 'application/json',
        ...(token ? { Authorization: `Bearer ${token}` } : {}),
        ...(collegeHeader ? { 'X-College-Id': collegeHeader } : {}),
      },
      body: formData,
    })
    const payload = await response.json().catch(() => ({}))
    if (!response.ok) {
      throw new Error(payload?.error?.message || payload?.message || 'Upload failed')
    }
    return payload
  },
  deleteQuestionMedia: (collegeId, questionId, mediaId) =>
    request(`/colleges/${collegeId}/questions/${questionId}/media/${mediaId}`, { method: 'DELETE' }),
  reviewQuestion: (collegeId, questionId, body) =>
    request(`/colleges/${collegeId}/questions/${questionId}/review`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  questionVersions: (collegeId, questionId) =>
    request(`/colleges/${collegeId}/questions/${questionId}/versions`),
  exportQuestions: async (collegeId, params = {}) => {
    const token = localStorage.getItem('cbt_token')
    const collegeHeader = localStorage.getItem('cbt_college_id')
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    const response = await fetch(`${API_BASE}/colleges/${collegeId}/questions/export${qs ? `?${qs}` : ''}`, {
      headers: {
        Accept: 'text/csv',
        ...(token ? { Authorization: `Bearer ${token}` } : {}),
        ...(collegeHeader ? { 'X-College-Id': collegeHeader } : {}),
      },
    })
    if (!response.ok) {
      const payload = await response.json().catch(() => ({}))
      throw new Error(payload?.error?.message || payload?.message || 'Export failed')
    }
    const blob = await response.blob()
    const disposition = response.headers.get('Content-Disposition') || ''
    const match = disposition.match(/filename="?([^"]+)"?/i)
    return { blob, filename: match?.[1] || `questions-${collegeId}.csv` }
  },
  questionImportTemplate: async (collegeId) => {
    const token = localStorage.getItem('cbt_token')
    const collegeHeader = localStorage.getItem('cbt_college_id')
    const response = await fetch(`${API_BASE}/colleges/${collegeId}/questions/import-template`, {
      headers: {
        Accept: 'text/csv',
        ...(token ? { Authorization: `Bearer ${token}` } : {}),
        ...(collegeHeader ? { 'X-College-Id': collegeHeader } : {}),
      },
    })
    if (!response.ok) {
      const payload = await response.json().catch(() => ({}))
      throw new Error(payload?.error?.message || payload?.message || 'Template download failed')
    }
    const blob = await response.blob()
    return { blob, filename: 'question-import-template.csv' }
  },
  importQuestions: async (collegeId, formData) => {
    const token = localStorage.getItem('cbt_token')
    const collegeHeader = localStorage.getItem('cbt_college_id')
    const response = await fetch(`${API_BASE}/colleges/${collegeId}/questions/import`, {
      method: 'POST',
      headers: {
        Accept: 'application/json',
        ...(token ? { Authorization: `Bearer ${token}` } : {}),
        ...(collegeHeader ? { 'X-College-Id': collegeHeader } : {}),
      },
      body: formData,
    })
    const payload = await response.json().catch(() => ({}))
    if (!response.ok) {
      throw new Error(payload?.error?.message || payload?.message || 'Import failed')
    }
    return payload
  },

  examinations: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/examinations${qs ? `?${qs}` : ''}`)
  },
  examination: (collegeId, examId) =>
    request(`/colleges/${collegeId}/examinations/${examId}`),
  createExamination: (collegeId, body) =>
    request(`/colleges/${collegeId}/examinations`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  updateExamination: (collegeId, examId, body) =>
    request(`/colleges/${collegeId}/examinations/${examId}`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  deleteExamination: (collegeId, examId) =>
    request(`/colleges/${collegeId}/examinations/${examId}`, {
      method: 'DELETE',
    }),
  addExaminationItems: (collegeId, examId, body) =>
    request(`/colleges/${collegeId}/examinations/${examId}/items`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  removeExaminationItem: (collegeId, examId, itemId) =>
    request(`/colleges/${collegeId}/examinations/${examId}/items/${itemId}`, {
      method: 'DELETE',
    }),
  addExaminationPool: (collegeId, examId, body) =>
    request(`/colleges/${collegeId}/examinations/${examId}/pools`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  removeExaminationPool: (collegeId, examId, poolId) =>
    request(`/colleges/${collegeId}/examinations/${examId}/pools/${poolId}`, {
      method: 'DELETE',
    }),
  addExaminationSection: (collegeId, examId, body) =>
    request(`/colleges/${collegeId}/examinations/${examId}/sections`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  examinationPreview: (collegeId, examId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/examinations/${examId}/preview${qs ? `?${qs}` : ''}`)
  },
  submitExamination: (collegeId, examId) =>
    request(`/colleges/${collegeId}/examinations/${examId}/submit`, { method: 'POST' }),
  revertExaminationDraft: (collegeId, examId) =>
    request(`/colleges/${collegeId}/examinations/${examId}/revert-draft`, { method: 'POST' }),

  examinationWorkflow: (collegeId) =>
    request(`/colleges/${collegeId}/examination-workflow`),
  updateExaminationWorkflow: (collegeId, body) =>
    request(`/colleges/${collegeId}/examination-workflow`, {
      method: 'PATCH',
      body: JSON.stringify(body),
    }),
  examinationQueue: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/examination-queue${qs ? `?${qs}` : ''}`)
  },
  startExaminationReview: (collegeId, examId) =>
    request(`/colleges/${collegeId}/examinations/${examId}/start-review`, { method: 'POST' }),
  returnExamination: (collegeId, examId, body) =>
    request(`/colleges/${collegeId}/examinations/${examId}/return`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  approveExamination: (collegeId, examId, body = {}) =>
    request(`/colleges/${collegeId}/examinations/${examId}/approve`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  publishExamination: (collegeId, examId, body = {}) =>
    request(`/colleges/${collegeId}/examinations/${examId}/publish`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  unpublishExamination: (collegeId, examId) =>
    request(`/colleges/${collegeId}/examinations/${examId}/unpublish`, {
      method: 'POST',
    }),
  assignExaminationCentres: (collegeId, examId, body) =>
    request(`/colleges/${collegeId}/examinations/${examId}/assign-centres`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  examinationWorkflowEvents: (collegeId, examId) =>
    request(`/colleges/${collegeId}/examinations/${examId}/workflow-events`),
  examinationPackages: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/examination-packages${qs ? `?${qs}` : ''}`)
  },
  examinationPackage: (collegeId, packageId) =>
    request(`/colleges/${collegeId}/examination-packages/${packageId}`),
  distributeExaminationPackage: (collegeId, packageId) =>
    request(`/colleges/${collegeId}/examination-packages/${packageId}/distribute`, {
      method: 'POST',
    }),

  results: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/results${qs ? `?${qs}` : ''}`)
  },
  result: (collegeId, resultId) =>
    request(`/colleges/${collegeId}/results/${resultId}`),
  approveResult: (collegeId, resultId) =>
    request(`/colleges/${collegeId}/results/${resultId}/approve`, { method: 'POST' }),
  publishResult: (collegeId, resultId) =>
    request(`/colleges/${collegeId}/results/${resultId}/publish`, { method: 'POST' }),
  scoreInboundResults: (collegeId, examId, body = {}) =>
    request(`/colleges/${collegeId}/examinations/${examId}/score-inbound`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),

  monitoringOverview: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/monitoring/overview${qs ? `?${qs}` : ''}`)
  },
  monitoringCentres: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/monitoring/centres${qs ? `?${qs}` : ''}`)
  },
  monitoringActivity: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/monitoring/activity${qs ? `?${qs}` : ''}`)
  },

  reportsSummary: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/reports/summary${qs ? `?${qs}` : ''}`)
  },
  reportsAttendance: (collegeId, params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/colleges/${collegeId}/reports/attendance${qs ? `?${qs}` : ''}`)
  },
  exportResults: async (collegeId, params = {}) => {
    const token = localStorage.getItem('cbt_token')
    const collegeHeader = localStorage.getItem('cbt_college_id')
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    const response = await fetch(
      `${API_BASE}/colleges/${collegeId}/results/export${qs ? `?${qs}` : ''}`,
      {
        headers: {
          Accept: 'text/csv',
          ...(token ? { Authorization: `Bearer ${token}` } : {}),
          ...(collegeHeader ? { 'X-College-Id': collegeHeader } : {}),
        },
      },
    )
    if (!response.ok) {
      const payload = await response.json().catch(() => ({}))
      throw new Error(payload?.error?.message || payload?.message || 'Export failed')
    }
    const blob = await response.blob()
    const disposition = response.headers.get('Content-Disposition') || ''
    const match = disposition.match(/filename="?([^"]+)"?/i)
    return { blob, filename: match?.[1] || `results-${collegeId}.csv` }
  },

  centres: (params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/centres${qs ? `?${qs}` : ''}`)
  },
  centreServers: (params = {}) => {
    const qs = new URLSearchParams(
      Object.entries(params).filter(([, v]) => v !== undefined && v !== null && v !== ''),
    ).toString()
    return request(`/centre-servers${qs ? `?${qs}` : ''}`)
  },
  collegeCentres: (collegeId) => request(`/colleges/${collegeId}/centres`),
  centre: (centreId) => request(`/centres/${centreId}`),
  createCentre: (body) =>
    request('/centres', { method: 'POST', body: JSON.stringify(body) }),
  updateCentre: (centreId, body) =>
    request(`/centres/${centreId}`, { method: 'PATCH', body: JSON.stringify(body) }),
  approveCentre: (centreId) =>
    request(`/centres/${centreId}/approve`, { method: 'POST' }),
  activateCentre: (centreId) =>
    request(`/centres/${centreId}/activate`, { method: 'POST' }),
  suspendCentre: (centreId, body = {}) =>
    request(`/centres/${centreId}/suspend`, { method: 'POST', body: JSON.stringify(body) }),
  authorizeCentreCollege: (centreId, body) =>
    request(`/centres/${centreId}/authorize-college`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  registerCentreServer: (centreId, body) =>
    request(`/centres/${centreId}/servers`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  activateCentreServer: (centreId, serverId) =>
    request(`/centres/${centreId}/servers/${serverId}/activate`, { method: 'POST' }),
  revokeCentreServer: (centreId, serverId, body = {}) =>
    request(`/centres/${centreId}/servers/${serverId}/revoke`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
}
