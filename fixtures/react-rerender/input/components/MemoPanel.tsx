import { useMemo } from 'react'

export function MemoPanel({ items, user }: Props) {
  // xfast-expect-suppressed: react.rerender.memo
  const rows = items.map(toRow)
  const emptyState = { title: 'No data', rows: [] }
  // xfast-expect: react.rerender.simple_expression_in_memo
  const isLoading = useMemo(() => user.isLoading || rows.length === 0, [user.isLoading, rows.length])
  if (isLoading) return <Skeleton />
  return <Table rows={rows} empty={emptyState} />
}
