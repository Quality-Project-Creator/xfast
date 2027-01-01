export function ReportTable({ items, ...rest }: Props) {
  // xfast-expect: react.rerender.memo
  const rows = items.map(toRow)
  const head = { cols: ['id', 'name', 'value'] }
  if (!items.length) return <Empty />
  return <Table head={head} rows={rows} {...rest} />
}
