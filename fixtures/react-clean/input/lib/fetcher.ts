export async function fetchSummary() {
  return { title: 'summary' }
}

export async function fetchHighlights() {
  return [{ id: 1 }]
}

export async function fetchBoth() {
  return Promise.all([fetchSummary(), fetchHighlights()])
}
