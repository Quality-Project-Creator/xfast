"use client";

import type { ListItem } from ".";

export default function FilterItemDropdown({ list }: { list: ListItem[] }) {
  return <div>{list.length}</div>;
}
