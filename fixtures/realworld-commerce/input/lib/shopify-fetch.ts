export async function getMenu(handle: string) {
  const res = await shopifyFetch(handle);
  return (
    res.body?.data?.menu?.items.map((item: { title: string }) => ({
      title: item.title,
    })) || []
  );
}
