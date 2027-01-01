export default async function DashboardLayout({ children }: { children: React.ReactNode }) {
  const user = await getCurrentUser();
  return <section data-user={user.id}>{children}</section>;
}
