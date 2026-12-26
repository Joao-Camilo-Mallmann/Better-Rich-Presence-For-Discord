import APP_CATALOG_JSON from "../../apps.json";
import type { AppRule } from "../types";
import type { AppDefinition } from "./app-types";

const catalog = APP_CATALOG_JSON as AppDefinition[];

/** `process_name` of the reserved entry that ranks Claude Code sessions. */
export const CLAUDE_CODE_RULE_ID = "claude_code";

/** The form process names are compared in. Must match `normalize_process_name`
 *  in `domain/app_name.rs`. */
export function normalizeProcessName(name: string): string {
  const lower = name.trim().toLowerCase();
  return lower.endsWith(".exe") ? lower.slice(0, -4) : lower;
}

const byExecutable = new Map<string, AppDefinition>();
for (const app of catalog) {
  for (const executable of app.executables) {
    const name = normalizeProcessName(executable);
    if (!byExecutable.has(name)) byExecutable.set(name, app);
  }
}

/** The app that owns a process name. */
export function findByExecutable(processName: string): AppDefinition | undefined {
  return byExecutable.get(normalizeProcessName(processName));
}

/** For icons only: a rule image can be a catalog id. A process must not be looked
 *  up this way, because some entries have an id but no executable. */
export function findByIdOrExecutable(key: string): AppDefinition | undefined {
  const trimmed = key.trim();
  return catalog.find((app) => app.id === trimmed) ?? findByExecutable(trimmed);
}

/** The rule that already applies to a process: the same name, or another
 *  executable of the same catalog app. */
export function findCoveringRule(
  rules: AppRule[],
  processName: string,
): AppRule | undefined {
  const name = normalizeProcessName(processName);
  const app = findByExecutable(processName);
  return rules.find((rule) => {
    if (rule.process_name === CLAUDE_CODE_RULE_ID) return false;
    if (normalizeProcessName(rule.process_name) === name) return true;
    return app !== undefined && findByExecutable(rule.process_name) === app;
  });
}
