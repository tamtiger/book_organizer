import { useCallback, useState } from "react";
import type { Api } from "./api";
import { isErrorDto } from "./api";
import { ExportButton } from "./screens/ExportButton";
import { GroupsScreen } from "./screens/GroupsScreen";
import { HistoryScreen } from "./screens/HistoryScreen";
import { OrganizeScreen } from "./screens/OrganizeScreen";
import { PlanScreen } from "./screens/PlanScreen";
import { RenameScreen } from "./screens/RenameScreen";
import { ScanScreen } from "./screens/ScanScreen";
import { SettingsScreen } from "./screens/SettingsScreen";
import { SimilarScreen } from "./screens/SimilarScreen";
import { defaultSelection, mergeSelection, toggle, type Selection } from "./selection";
import { S } from "./strings";
import type { GroupDto } from "./types";

type Screen = "scan" | "groups" | "organize" | "rename" | "similar" | "plan" | "history" | "settings";

export function App({ api }: { api: Api }) {
  const [screen, setScreen] = useState<Screen>("scan");
  const [error, setError] = useState<string | null>(null);
  const [groups, setGroups] = useState<GroupDto[] | null>(null);
  const [selection, setSelection] = useState<Selection>({});
  const [needsRescan, setNeedsRescan] = useState(false);

  const fail = useCallback((e: unknown) => {
    setError(isErrorDto(e) ? e.message : S.errors.generic);
  }, []);

  /**
   * `keepMarks` is true only for a scan the user did not ask for (the folder watcher): their marks
   * stay. A manual scan or a change of the keep rules starts over from the default marks.
   */
  const loadGroups = useCallback(async (keepMarks: boolean, afterScan = true) => {
    try {
      const gs = await api.groups();
      setGroups(gs);
      setSelection((prev) => (keepMarks ? mergeSelection(prev, gs) : defaultSelection(gs)));
      if (afterScan) setNeedsRescan(false);
    } catch (e) {
      fail(e);
    }
  }, [api, fail]);

  const nav: [Screen, string][] = [
    ["scan", S.nav.scan],
    ["groups", S.nav.groups],
    ["organize", S.nav.organize],
    ["rename", S.nav.rename],
    ["similar", S.nav.similar],
    ["plan", S.nav.plan],
    ["history", S.nav.history],
    ["settings", S.nav.settings],
  ];

  return (
    <div className="app">
      <header>
        <h1>{S.appName}</h1>
        <nav aria-label={S.nav.label}>
          {nav.map(([id, label]) => (
            <button key={id} aria-current={screen === id ? "page" : undefined} onClick={() => setScreen(id)}>
              {label}
            </button>
          ))}
        </nav>
      </header>
      {error && (
        <div role="alert" className="error">
          <span>{error}</span>
          <button onClick={() => setError(null)}>{S.errors.dismiss}</button>
        </div>
      )}
      <main>
        {/* Always mounted (only hidden) so scan events are never missed while on another screen. */}
        <div hidden={screen !== "scan"}>
          <ScanScreen
            api={api}
            onError={fail}
            onScanned={async (manual) => {
              await loadGroups(!manual);
            }}
            onViewGroups={() => setScreen("groups")}
          />
        </div>
        {screen === "groups" && groups !== null && groups.length > 0 && <ExportButton api={api} kind="duplicates" onError={fail} />}
        {screen === "groups" && (
          <GroupsScreen
            groups={groups}
            selection={selection}
            needsRescan={needsRescan}
            onToggle={(g, id) => setSelection((s) => toggle(s, g, id))}
            onToPlan={() => setScreen("plan")}
          />
        )}
        {screen === "organize" && <OrganizeScreen api={api} onError={fail} />}
        {screen === "rename" && <RenameScreen api={api} onError={fail} />}
        {screen === "similar" && <SimilarScreen api={api} onError={fail} />}
        {screen === "plan" && (
          <PlanScreen
            api={api}
            selection={selection}
            onError={fail}
            onApplied={() => {
              setNeedsRescan(true);
              setSelection({});
            }}
            onGoHistory={() => setScreen("history")}
          />
        )}
        {screen === "history" && <HistoryScreen api={api} onError={fail} />}
        {screen === "settings" && <SettingsScreen api={api} onError={fail} onKeepRulesChanged={() => groups !== null && void loadGroups(false, false)} />}
      </main>
    </div>
  );
}
