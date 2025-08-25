import './globals.css'
import { Providers } from '@/lib/providers'

export const metadata = {
  title: 'TokenEstate - Fractional Real Estate Investment',
  description: 'Invest in fractional real estate ownership through blockchain technology',
  keywords: ['real estate', 'investment', 'blockchain', 'fractional ownership', 'andromeda'],
  authors: [{ name: 'TokenEstate' }],
  viewport: 'width=device-width, initial-scale=1',
}

export default function RootLayout({
  children,
}: {
  children: React.ReactNode
}) {
  return (
    <html lang="en">
      <body>
        <Providers>
          <div id="root">
            {children}
          </div>
        </Providers>
      </body>
    </html>
  )
}
