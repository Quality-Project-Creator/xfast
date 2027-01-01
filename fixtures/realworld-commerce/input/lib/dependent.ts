export async function loadOrder(orderId: string) {
  const order = await fetchOrder(orderId)
  const items = await fetchItems(order.id)
  return { order, items }
}
