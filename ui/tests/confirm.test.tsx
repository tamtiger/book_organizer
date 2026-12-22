/// <reference types="vite/client" />
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ConfirmDialog } from "../src/ConfirmDialog";

const open = (input?: { label: string; initial: string }) => {
  const onConfirm = vi.fn();
  const onClose = vi.fn();
  render(<ConfirmDialog title="Xóa mục?" message="Sẽ mất mục." confirmLabel="Xóa" input={input} onConfirm={onConfirm} onClose={onClose} />);
  return { onConfirm, onClose, user: userEvent.setup() };
};

describe("ConfirmDialog", () => {
  it("starts on Hủy, so Enter never destroys anything", async () => {
    const { onConfirm, onClose, user } = open();
    expect(screen.getByRole("button", { name: "Hủy" })).toHaveFocus();
    await user.keyboard("{Enter}");
    expect(onConfirm).not.toHaveBeenCalled();
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("closes on Escape without confirming", async () => {
    const { onConfirm, onClose, user } = open();
    await user.keyboard("{Escape}");
    expect(onConfirm).not.toHaveBeenCalled();
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("hands back the edited text, and Enter in the box confirms", async () => {
    const { onConfirm, onClose, user } = open({ label: "Tên mới", initial: "Cũ" });
    const box = screen.getByRole("textbox", { name: "Tên mới" });
    expect(box).toHaveValue("Cũ");
    await user.clear(box);
    await user.type(box, "Mới{Enter}");
    expect(onConfirm).toHaveBeenCalledWith("Mới");
    expect(onClose).toHaveBeenCalledOnce();
  });
});

describe("browser dialogs", () => {
  it("are never used: in the app they return a promise, so a guard on them always passes", () => {
    const sources = import.meta.glob("../src/**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
    expect(Object.keys(sources).length).toBeGreaterThan(10);
    const offenders = Object.keys(sources).filter((f) => /window\.(confirm|prompt|alert)\s*\(/.test(sources[f]!));
    expect(offenders).toEqual([]);
  });
});
