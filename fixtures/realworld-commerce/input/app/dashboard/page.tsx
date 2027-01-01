export default async function DashboardPage() {
  const data = await getDashboardData();
  return <main>{data.title}</main>;
}
