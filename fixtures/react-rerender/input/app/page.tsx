import { Header } from '../components/Header'
import { MemoPanel } from '../components/MemoPanel'
import { ReportTable } from '../components/ReportTable'

export default function Page() {
  return (
    <main>
      <Header user={user} notifications={notifications} />
      <MemoPanel items={items} user={user} />
      <ReportTable items={items} />
    </main>
  )
}
