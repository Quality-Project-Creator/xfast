export async function firstPage(props: { params: Promise<{ page: string }> }) {
  const params = await props.params;
  const page = await getPage(params.page);
  if (!page) return null;
  return page;
}

export async function secondPage(props: { params: Promise<{ page: string }> }) {
  const params = await props.params;
  const page = await getPage(params.page);
  if (!page) return null;
  return page;
}
