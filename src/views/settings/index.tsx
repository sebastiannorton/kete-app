import { setMode, setSetting } from "../../lib/api";
import type { Settings, Tooltip as TooltipData } from "../../../packages/shared-types/src/index";
import Tooltip from "../../components/Tooltip";

export default function SettingsView({
  settings,
  tooltips,
  onSaved,
}: {
  settings: Settings;
  tooltips: TooltipData[];
  onSaved: () => void;
}) {
  async function update(key: string, value: string) {
    await setSetting(key, value);
    onSaved();
  }

  return (
    <div className="view">
      <h2>Settings</h2>

      <section className="setting-row">
        <div>
          <h3>
            Mode <Tooltip id={settings.mode === "advanced" ? "mode.advanced" : "mode.simple"} tooltips={tooltips} />
          </h3>
          <p>Simple hides advanced features; nothing is ever deleted.</p>
        </div>
        <div className="choice-row">
          <button
            className={settings.mode === "simple" ? "choice active" : "choice"}
            onClick={() => setMode("simple").then(onSaved)}
          >
            Simple
          </button>
          <button
            className={settings.mode === "advanced" ? "choice active" : "choice"}
            onClick={() => setMode("advanced").then(onSaved)}
          >
            Advanced
          </button>
        </div>
      </section>

      <section className="setting-row">
        <div>
          <h3>
            Invoicing <Tooltip id="toggle.invoicing" tooltips={tooltips} />
          </h3>
          <p>Off hides all invoicing UI; existing invoices are kept.</p>
        </div>
        <button className="choice" onClick={() => update("invoicing_enabled", settings.invoicing_enabled ? "0" : "1")}>
          {settings.invoicing_enabled ? "On" : "Off"}
        </button>
      </section>

      <section className="setting-row">
        <div>
          <h3>
            GST registered <Tooltip id="toggle.gst" tooltips={tooltips} />
          </h3>
          <p>Drives GST handling in ledgers, tax, and invoice compliance.</p>
        </div>
        <button className="choice" onClick={() => update("gst_registered", settings.gst_registered ? "0" : "1")}>
          {settings.gst_registered ? "Yes" : "No"}
        </button>
      </section>
    </div>
  );
}
