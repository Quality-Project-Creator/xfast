import { getCart } from "lib/shopify";

export default async function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  // Don't await the fetch, pass the Promise to the context provider
  const cart = getCart();

  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
