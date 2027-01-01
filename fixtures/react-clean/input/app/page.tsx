import { Suspense } from 'react'
import { Card } from '../components/Card'
import { fetchSummary, fetchHighlights } from '../lib/fetcher'

async function Summary() {
  const [summary, highlights] = await Promise.all([fetchSummary(), fetchHighlights()])
  return <Card title={summary.title} count={highlights.length} />
}

export default function Home() {
  return (
    <main>
      <h1>Xfast demo</h1>
      <Suspense fallback={<p>Loading</p>}>
        <Summary />
      </Suspense>
    </main>
  )
}
