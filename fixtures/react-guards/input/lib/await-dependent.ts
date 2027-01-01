export async function loadOrder(orderId: string) {
  const order = await fetchOrder(orderId)
  const items = await fetchItems(order.id)
  if (!items.length) return { order, items }
  return { order, items: sortItems(items) }
}
