import { Metadata } from 'next'

export const metadata: Metadata = {
  title: 'Portfolio - TokenEstate',
  description: 'Manage your real estate token portfolio and view investment performance.',
}

export default function PortfolioLayout({
  children,
}: {
  children: React.ReactNode
}) {
  return children
}
