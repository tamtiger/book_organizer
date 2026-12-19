import { useEffect, type RefObject } from "react";

/** Moves keyboard focus to `ref` each time `trigger` changes to a truthy value (e.g. a result appears). */
export function useFocusWhen(ref: RefObject<HTMLElement | null>, trigger: unknown): void {
  useEffect(() => {
    if (trigger) ref.current?.focus();
  }, [ref, trigger]);
}
