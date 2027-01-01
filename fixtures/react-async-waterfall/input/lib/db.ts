export function query<T>(table: string) {
  return { table, where: (id: string) => ({ table, id }) as T }
}
