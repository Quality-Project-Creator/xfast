export default async function DashboardPage() {
  const user = await getCurrentUser();
  return <main>{user.name}</main>;
}
