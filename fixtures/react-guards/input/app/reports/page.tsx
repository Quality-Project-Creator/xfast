import { Suspense } from 'react'

async function ReportBody() {
  const rows = await fetchReport()
  return <ul>{rows.map((r) => <li key={r.id}>{r.id}</li>)}</ul>
}

export default function ReportsPage() {
  return (
    <Suspense fallback={<p>Loading</p>}>
      <ReportBody />
    </Suspense>
  )
}
