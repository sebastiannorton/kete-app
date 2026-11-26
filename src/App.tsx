import { useEffect, useState } from "react";
import { getSettings, getTooltips } from "./lib/api";
import type { Settings, Tooltip } from "../packages/shared-types/src/index";
import Dashboard from "./views/dashboard";
import Ledger from "./views/ledger";
import Invoices from "./views/invoices";
import Tax from "./views/tax";
import SettingsView from "./views/settings";
import Onboarding from "./views/onboarding";

type View = "dashboard" | "ledger" | "invoices" | "tax" | "settings";

const NAV: { id: View; label: string }[] = [
  { id: "dashboard", label: "Dashboard" },
  { id: "ledger", label: "Ledger" },
  { id: "invoices", label: "Invoices" },
  { id: "tax", label: "Tax" },
  { id: "settings", label: "Settings" },
];

export default function App() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [tooltips, setTooltips] = useState<Tooltip[]>([]);
  const [view, setView] = useState<View>("dashboard");

  useEffect(() => {
    getTooltips().then(setTooltips).catch(console.error);
    getSettings().then(setSettings).catch(console.error);
  }, []);

  if (!settings) return <div className="loading">Loading Kete…</div>;

  if (!settings.mode) {
    return <Onboarding tooltips={tooltips} onDone={() => getSettings().then(setSettings)} />;
  }

  return (
    <div className="app">
      <header className="app-header">
        <h1>Kete</h1>
        <nav>
          {NAV.filter((n) => n.id !== "invoices" || settings.invoicing_enabled).map((n) => (
            <button
              key={n.id}
              className={view === n.id ? "nav-btn active" : "nav-btn"}
              onClick={() => setView(n.id)}
            >
              {n.label}
            </button>
          ))}
        </nav>
      </header>
      <main className="app-main">
        {view === "dashboard" && <Dashboard />}
        {view === "ledger" && <Ledger />}
        {view === "invoices" && settings.invoicing_enabled && <Invoices />}
        {view === "tax" && <Tax />}
        {view === "settings" && (
          <SettingsView
            settings={settings}
            tooltips={tooltips}
            onSaved={() => getSettings().then(setSettings)}
          />
        )}
      </main>
    </div>
  );
}
