import { Analytics } from '@vercel/analytics/react'

// xfast-expect: react.bundle.defer_third_party
export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html>
      <body>
        {children}
        <Analytics />
      </body>
    </html>
  )
}
