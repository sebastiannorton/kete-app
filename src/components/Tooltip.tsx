import { useState } from "react";
import type { Tooltip as TooltipData } from "../../packages/shared-types/src/index";

/** Question-mark tooltip: what it does, why you would use it, when you would not. */
export default function Tooltip({
  id,
  tooltips,
}: {
  id: string;
  tooltips: TooltipData[];
}) {
  const [open, setOpen] = useState(false);
  const tip = tooltips.find((t) => t.id === id);
  if (!tip) return null;
  return (
    <span className="tooltip">
      <button
        type="button"
        className="tooltip-btn"
        aria-label={`About ${tip.title}`}
        onClick={() => setOpen((o) => !o)}
      >
        ?
      </button>
      {open && (
        <span className="tooltip-popup" role="tooltip">
          <strong>{tip.title}</strong>
          <span>{tip.what}</span>
          <span>
            <em>Why:</em> {tip.why}
          </span>
          <span>
            <em>When not:</em> {tip.when_not}
          </span>
          <button type="button" onClick={() => setOpen(false)}>
            Close
          </button>
        </span>
      )}
    </span>
  );
}
