import { useId, useState, type FormEvent } from "react";
import { Modal } from "./Modal";
import { S } from "./strings";

interface Props {
  title: string;
  message?: string;
  confirmLabel: string;
  /** Asks for a line of text instead of a plain yes/no; its value goes to `onConfirm`. */
  input?: { label: string; initial: string };
  onConfirm: (value: string) => void;
  onClose: () => void;
}

/** The app's own confirmation: `window.confirm` cannot be used inside the webview. */
export function ConfirmDialog({ title, message, confirmLabel, input, onConfirm, onClose }: Props) {
  const id = useId();
  const [value, setValue] = useState(input?.initial ?? "");

  const submit = (e: FormEvent) => {
    e.preventDefault();
    onClose();
    onConfirm(value);
  };

  return (
    <Modal labelledBy={id} onClose={onClose}>
      <form onSubmit={submit}>
        <h3 id={id}>{title}</h3>
        {message && <p>{message}</p>}
        {input && (
          <label>
            {input.label}
            <input data-autofocus value={value} onChange={(e) => setValue(e.target.value)} />
          </label>
        )}
        <div className="row">
          <button type="button" data-autofocus={input ? undefined : true} onClick={onClose}>
            {S.dialog.cancel}
          </button>
          <button type="submit" className="primary">
            {confirmLabel}
          </button>
        </div>
      </form>
    </Modal>
  );
}
