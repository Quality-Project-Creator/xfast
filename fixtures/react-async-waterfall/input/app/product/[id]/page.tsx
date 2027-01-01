export default async function ProductPage({ params }: { params: { id: string } }) {
  // xfast-expect: react.async.suspense_boundaries
  const product = await fetchProduct(params.id)
  return <ProductView product={product} />
}
