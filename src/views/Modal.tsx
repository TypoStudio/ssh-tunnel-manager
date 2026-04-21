import { useEffect, type ReactNode } from "react";
import { IconClose } from "../icons";

export function Modal({
  title,
  onClose,
  width = "w-[520px]",
  children,
  footer,
}: {
  title: string;
  onClose: () => void;
  width?: string;
  children: ReactNode;
  footer?: ReactNode;
}) {
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        onClose();
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [onClose]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/30 backdrop-blur-[2px]"
      onClick={onClose}
    >
      <div
        className={`card ${width} flex max-h-[85vh] flex-col overflow-hidden`}
        style={{ boxShadow: "var(--shadow-pop)" }}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex h-11 shrink-0 items-center justify-between border-b border-[var(--c-border)] px-4">
          <h2 className="text-[13px] font-semibold">{title}</h2>
          <button className="btn-icon" onClick={onClose}>
            <IconClose />
          </button>
        </div>
        <div className="flex-1 overflow-auto scrollbar-thin p-4">{children}</div>
        {footer && (
          <div className="flex shrink-0 justify-end gap-2 border-t border-[var(--c-border)] px-4 py-2.5">
            {footer}
          </div>
        )}
      </div>
    </div>
  );
}
