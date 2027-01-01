export function Card({ title, count }: { title: string; count: number }) {
  return (
    <article>
      <h2>{title}</h2>
      <p>{count}</p>
    </article>
  )
}
