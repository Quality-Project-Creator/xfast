'use client'

import dynamic from 'next/dynamic'
import { Chart } from './chart/Chart'

const LazyChart = dynamic(() => import('./chart/Chart'), { ssr: false })

export function Panel() {
  return (
    <div>
      <LazyChart />
      <Chart />
    </div>
  )
}
