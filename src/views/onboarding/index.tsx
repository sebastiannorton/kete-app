import { useState } from "react";
import { setMode, setSetting } from "../../lib/api";
import type { Mode, Tooltip as TooltipData } from "../../../packages/shared-types/src/index";
import Tooltip from "../../components/Tooltip";

/** First run: choose mode, GST registration, invoicing. Persisted via settings. */
export default function Onboarding({
  tooltips,
  onDone,
}: {
  tooltips: TooltipData[];
  onDone: () => void;
}) {
  const [mode, setModeChoice] = useState<Mode | null>(null);
  const [gst, setGst] = useState<boolean | null>(null);
  const [invoicing, setInvoicing] = useState<boolean | null>(null);
  const [saving, setSaving] = useState(false);

  const ready = mode !== null && gst !== null && invoicing !== null;

  async function finish() {
    if (!ready) return;
    setSaving(true);
    try {
      await setMode(mode);
      await setSetting("gst_registered", gst ? "1" : "0");
      await setSetting("invoicing_enabled", invoicing ? "1" : "0");
      onDone();
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="onboarding">
      <h1>Welcome to Kete</h1>
      <p>Three quick questions. Your answers can be changed any time in Settings.</p>

      <section>
        <h2>
          Which mode? <Tooltip id={mode === "advanced" ? "mode.advanced" : "mode.simple"} tooltips={tooltips} />
        </h2>
        <div className="choice-row">
          <button className={mode === "simple" ? "choice active" : "choice"} onClick={() => setModeChoice("simple")}>
            Simple — everyday essentials
          </button>
          <button className={mode === "advanced" ? "choice active" : "choice"} onClick={() => setModeChoice("advanced")}>
            Advanced — everything, including forecasting
          </button>
        </div>
      </section>

      <section>
        <h2>
          Are you registered for GST? <Tooltip id="toggle.gst" tooltips={tooltips} />
        </h2>
        <div className="choice-row">
          <button className={gst === true ? "choice active" : "choice"} onClick={() => setGst(true)}>Yes</button>
          <button className={gst === false ? "choice active" : "choice"} onClick={() => setGst(false)}>No</button>
        </div>
      </section>

      <section>
        <h2>
          Do you invoice clients? <Tooltip id="toggle.invoicing" tooltips={tooltips} />
        </h2>
        <div className="choice-row">
          <button className={invoicing === true ? "choice active" : "choice"} onClick={() => setInvoicing(true)}>Yes</button>
          <button className={invoicing === false ? "choice active" : "choice"} onClick={() => setInvoicing(false)}>No</button>
        </div>
      </section>

      <button className="primary" disabled={!ready || saving} onClick={finish}>
        {saving ? "Saving…" : "Start using Kete"}
      </button>
    </div>
  );
}
