import jsPDF from 'jspdf'
import autoTable from 'jspdf-autotable'
import * as XLSX from 'xlsx'

function safeFilename(name) {
  return String(name || 'export')
    .trim()
    .replace(/[^\w\-]+/g, '-')
    .replace(/-+/g, '-')
    .replace(/^-|-$/g, '')
    .toLowerCase() || 'export'
}

function stamp() {
  const d = new Date()
  const pad = (n) => String(n).padStart(2, '0')
  return `${d.getFullYear()}${pad(d.getMonth() + 1)}${pad(d.getDate())}-${pad(d.getHours())}${pad(d.getMinutes())}`
}

/** @param {Array<{label: string, value: (row: any) => string|number|null|undefined}>} columns */
export function buildMatrix(columns, rows) {
  const headers = columns.map((c) => c.label)
  const body = rows.map((row) =>
    columns.map((c) => {
      const raw = c.value ? c.value(row) : row?.[c.key]
      if (raw == null) return ''
      return String(raw)
    }),
  )
  return { headers, body }
}

function downloadBlob(blob, filename) {
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = filename
  a.click()
  URL.revokeObjectURL(url)
}

function csvEscape(value) {
  const s = String(value ?? '')
  if (/[",\n\r]/.test(s)) return `"${s.replace(/"/g, '""')}"`
  return s
}

export function exportCsv(filename, columns, rows) {
  const { headers, body } = buildMatrix(columns, rows)
  const lines = [headers.map(csvEscape).join(',')]
  for (const row of body) lines.push(row.map(csvEscape).join(','))
  const blob = new Blob([`\uFEFF${lines.join('\n')}`], { type: 'text/csv;charset=utf-8' })
  downloadBlob(blob, `${safeFilename(filename)}-${stamp()}.csv`)
}

export function exportExcel(filename, columns, rows, sheetName = 'Sheet1') {
  const { headers, body } = buildMatrix(columns, rows)
  const sheet = XLSX.utils.aoa_to_sheet([headers, ...body])
  const book = XLSX.utils.book_new()
  XLSX.utils.book_append_sheet(book, sheet, sheetName.slice(0, 31) || 'Sheet1')
  XLSX.writeFile(book, `${safeFilename(filename)}-${stamp()}.xlsx`)
}

export function exportPdf(filename, columns, rows, title = 'Export') {
  const { headers, body } = buildMatrix(columns, rows)
  const doc = new jsPDF({ orientation: headers.length > 5 ? 'landscape' : 'portrait' })
  doc.setFontSize(13)
  doc.text(String(title), 14, 16)
  doc.setFontSize(9)
  doc.setTextColor(100)
  doc.text(`Generated ${new Date().toLocaleString()} · ${rows.length} records`, 14, 22)
  autoTable(doc, {
    head: [headers],
    body,
    startY: 26,
    styles: { fontSize: 8, cellPadding: 2.5 },
    headStyles: { fillColor: [11, 30, 75], textColor: 255 },
    alternateRowStyles: { fillColor: [245, 248, 252] },
  })
  doc.save(`${safeFilename(filename)}-${stamp()}.pdf`)
}

export async function copyTable(columns, rows) {
  const { headers, body } = buildMatrix(columns, rows)
  const tsv = [headers.join('\t'), ...body.map((r) => r.join('\t'))].join('\n')
  if (navigator.clipboard?.writeText) {
    await navigator.clipboard.writeText(tsv)
    return
  }
  const ta = document.createElement('textarea')
  ta.value = tsv
  ta.setAttribute('readonly', '')
  ta.style.position = 'fixed'
  ta.style.left = '-9999px'
  document.body.appendChild(ta)
  ta.select()
  document.execCommand('copy')
  document.body.removeChild(ta)
}

export function printTable(columns, rows, title = 'Print') {
  const { headers, body } = buildMatrix(columns, rows)
  const escape = (s) =>
    String(s ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')

  const head = headers.map((h) => `<th>${escape(h)}</th>`).join('')
  const trs = body
    .map((row) => `<tr>${row.map((cell) => `<td>${escape(cell)}</td>`).join('')}</tr>`)
    .join('')

  const html = `<!DOCTYPE html>
<html>
<head>
  <meta charset="utf-8" />
  <title>${escape(title)}</title>
  <style>
    body { font-family: system-ui, -apple-system, sans-serif; color: #0b1e4b; margin: 24px; }
    h1 { font-size: 18px; margin: 0 0 4px; }
    p { font-size: 12px; color: #546578; margin: 0 0 16px; }
    table { width: 100%; border-collapse: collapse; font-size: 12px; }
    th, td { border: 1px solid #d5e0f0; padding: 8px 10px; text-align: left; }
    th { background: #0b1e4b; color: #fff; }
    tr:nth-child(even) td { background: #f5f8fc; }
    @media print { body { margin: 12px; } }
  </style>
</head>
<body>
  <h1>${escape(title)}</h1>
  <p>${rows.length} records · ${escape(new Date().toLocaleString())}</p>
  <table><thead><tr>${head}</tr></thead><tbody>${trs}</tbody></table>
  <script>window.onload = function () { window.focus(); window.print(); }<\/script>
</body>
</html>`

  const win = window.open('', '_blank', 'noopener,noreferrer,width=960,height=720')
  if (!win) throw new Error('Pop-up blocked. Allow pop-ups to print.')
  win.document.open()
  win.document.write(html)
  win.document.close()
}
