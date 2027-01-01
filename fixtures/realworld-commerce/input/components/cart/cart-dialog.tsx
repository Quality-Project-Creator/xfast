"use client";

import clsx from "clsx";
import { Dialog, Transition } from "@headlessui/react";

export function CartDialog({ open }: { open: boolean }) {
  return (
    <Dialog open={open} className={clsx("cart-dialog")}>
      <Transition show={open}>{null}</Transition>
    </Dialog>
  );
}
