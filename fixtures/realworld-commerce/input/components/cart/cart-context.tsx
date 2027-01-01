"use client";

type CartContextType = {
  cartPromise: Promise<unknown>;
};

export function updateLines(
  items: { quantity: number }[],
  updateType: "plus" | "delete",
) {
  if (updateType === "delete") return null;
  const rows = items.map((item) => ({ quantity: item.quantity + 1 }));
  const total = rows.reduce((sum, item) => sum + item.quantity, 0);
  return total;
}
