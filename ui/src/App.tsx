import { useCallback, useEffect, useState, type ReactNode } from "react";
import type { Api } from "./api";
import { isErrorDto } from "./api";
import { GroupsScreen } from "./screens/GroupsScreen";
import { HistoryScreen } from "./screens/HistoryScreen";
import { OrganizeScreen } from "./screens/OrganizeScreen";
import { PlanScreen } from "./screens/PlanScreen";
import { RenameScreen } from "./screens/RenameScreen";
import { ScanScreen } from "./screens/ScanScreen";
import { SettingsScreen } from "./screens/SettingsScreen";
import { SimilarScreen } from "./screens/SimilarScreen";
import { NavIcon, BookIcon } from "./icons";
import { defaultSelection, keepOnly, mergeSelection, toggle, type Selection } from "./selection";
import { S } from "./strings";
import type { GroupDto } from "./types";

type Screen = "scan" | "groups" | "organize" | "rename" | "similar" | "plan" | "history" | "settings";
/** The three views of the one "Trùng lặp" screen. */
const DUPLICATES: Screen[] = ["groups", "similar", "plan"];

export function App({ api }: { api: Api }) {
  const [screen, setScreen] = useState<Screen>("scan");
  const [error, setError] = useState<string | null>(null);
  const [groups, setGroups] = useState<GroupDto[] | null>(null);
  const [selection, setSelection] = useState<Selection>({});
  const [needsRescan, setNeedsRescan] = useState(false);
  // screens opened at least once stay mounted (only hidden) so typed filters and a running apply survive
  const [visited, setVisited] = useState<Set<Screen>>(() => new Set<Screen>(["scan"]));
  // bumped when the data under the organize, rename and similar screens changed (scan, apply, undo, saved settings)
  const [dataVersion, setDataVersion] = useState(0);
  // bumped when the plan must start over: after a scan or an undo done elsewhere
  const [planVersion, setPlanVersion] = useState(0);

  /** The view of "Trùng lặp" to come back to. */
  const [duplicatesView, setDuplicatesView] = useState<Screen>("groups");

  const go = (s: Screen) => {
    if (DUPLICATES.includes(s)) setDuplicatesView(s);
    setVisited((v) => (v.has(s) ? v : new Set(v).add(s)));
    setError(null); // an error belongs to the screen where it happened
    setScreen(s);
  };
  const kept = (s: Screen, node: ReactNode) =>
    visited.has(s) ? <div hidden={screen !== s}>{node}</div> : null;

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
      setError(null);
      setSelection((prev) => (keepMarks ? mergeSelection(prev, gs) : defaultSelection(gs)));
      if (afterScan) {
        setNeedsRescan(false);
        setDataVersion((v) => v + 1);
        setPlanVersion((v) => v + 1);
      }
    } catch (e) {
      fail(e);
    }
  }, [api, fail]);

  // the database keeps the last scan across restarts: show its duplicate groups again
  useEffect(() => {
    void api
      .lastScan()
      .then((last) => (last.roots.length > 0 ? loadGroups(false, false) : undefined))
      .catch(fail);
  }, [api, loadGroups, fail]);

  const nav: [string, [Screen, string][]][] = [
    [S.nav.prepare, [["scan", S.nav.scan], ["organize", S.nav.organize], ["rename", S.nav.rename]]],
    [S.nav.cleanup, [["groups", S.nav.duplicates]]],
    [S.nav.system, [["history", S.nav.history], ["settings", S.nav.settings]]],
  ];

  return (
    <div className="app">
      <aside className="sidebar">
        <div className="brand">
          <span className="brand-mark">
            <BookIcon />
          </span>
          <h1>{S.appName}</h1>
        </div>
        <nav aria-label={S.nav.label}>
          {nav.map(([group, items]) => (
            <div key={group} role="group" aria-label={group} className="nav-group">
              <span className="nav-title" aria-hidden="true">
                {group}
              </span>
              {items.map(([id, label]) => (
                <button
                  key={id}
                  aria-current={screen === id || (id === "groups" && DUPLICATES.includes(screen)) ? "page" : undefined}
                  onClick={() => go(id === "groups" ? duplicatesView : id)}
                >
                  <span className="nav-icon">
                    <NavIcon name={id} />
                  </span>
                  <span>{label}</span>
                </button>
              ))}
            </div>
          ))}
        </nav>
      </aside>
      <div className="content">
        {error && (
          <div role="alert" className="error">
            <span>{error}</span>
            <button onClick={() => setError(null)}>{S.errors.dismiss}</button>
          </div>
        )}
        <main>
        {DUPLICATES.includes(screen) && (
          <div className="filters tabs" role="group" aria-label={S.nav.duplicates}>
            {(
              [
                ["groups", S.nav.identical],
                ["similar", S.nav.similar],
                ["plan", S.nav.plan],
              ] as [Screen, string][]
            ).map(([id, label]) => (
              <button key={id} aria-pressed={screen === id} onClick={() => go(id)}>
                {label}
              </button>
            ))}
          </div>
        )}
        {/* Always mounted (only hidden) so scan events are never missed while on another screen. */}
        <div hidden={screen !== "scan"}>
          <ScanScreen
            api={api}
            onError={fail}
            onScanned={async (manual) => {
              await loadGroups(!manual);
            }}
            onViewGroups={() => go("groups")}
          />
        </div>
        {screen === "groups" && (
          <GroupsScreen
            api={api}
            onError={fail}
            groups={groups}
            selection={selection}
            needsRescan={needsRescan}
            onToggle={(g, id) => setSelection((s) => toggle(s, g, id))}
            onKeep={(g, id) => setSelection((s) => keepOnly(s, g, id))}
            onGoScan={() => go("scan")}
            onToPlan={() => go("plan")}
            onPageApplied={(ids, clean) => {
              if (clean) {
                const drop = new Set(ids);
                setGroups((cur) => (cur ? cur.filter((g) => !drop.has(g.id)) : cur));
                setSelection((s) => {
                  const next = { ...s };
                  for (const id of ids) delete next[id];
                  return next;
                });
              } else {
                setNeedsRescan(true);
              }
              setDataVersion((v) => v + 1);
              setPlanVersion((v) => v + 1);
            }}
          />
        )}
        {kept("organize", <OrganizeScreen api={api} onError={fail} active={screen === "organize"} version={dataVersion} />)}
        {kept("rename", <RenameScreen api={api} onError={fail} active={screen === "rename"} version={dataVersion} />)}
        {kept("similar", <SimilarScreen api={api} onError={fail} active={screen === "similar"} version={dataVersion} />)}
        {kept(
          "plan",
          <PlanScreen
            version={planVersion}
            api={api}
            selection={selection}
            active={screen === "plan"}
            onError={fail}
            onApplied={() => {
              setNeedsRescan(true);
              setSelection({});
              setDataVersion((v) => v + 1);
            }}
            onApplyFailed={() => {
              setNeedsRescan(true);
              setDataVersion((v) => v + 1);
            }}
            onUndone={() => {
              setNeedsRescan(true);
              setDataVersion((v) => v + 1);
            }}
            onGoHistory={() => go("history")}
          />,
        )}
        {screen === "history" && (
          <HistoryScreen
            api={api}
            onError={fail}
            onUndone={() => {
              setNeedsRescan(true);
              setDataVersion((v) => v + 1);
              setPlanVersion((v) => v + 1);
            }}
          />
        )}
        {screen === "settings" && <SettingsScreen api={api} onError={fail} onSaved={() => {
          setError(null);
          setDataVersion((v) => v + 1);
        }} onRootForgotten={() => {
          setDataVersion((v) => v + 1);
          if (groups !== null) void loadGroups(true, false);
        }} onKeepRulesChanged={() => groups !== null && void loadGroups(false, false)} />}
        </main>
      </div>
    </div>
  );
}
