import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { AppRule, RulePreview } from "../types";

/** How a rule would look on Discord while it is being edited: `undefined` until the
 *  first answer, `null` when there is none. */
export function useRulePreview(rule: AppRule) {
  const [preview, setPreview] = useState<RulePreview | null | undefined>();
  const ruleJson = JSON.stringify(rule);

  useEffect(() => {
    let isCurrent = true;
    const load = async () => {
      let next: RulePreview | null = null;
      try {
        next = await invoke<RulePreview | null>("preview_app_rule", {
          rule: JSON.parse(ruleJson),
        });
      } catch (error) {
        console.error("Failed to preview the app:", error);
      }
      // An answer for text that has changed since is dropped.
      if (isCurrent) setPreview(next);
    };
    load();
    return () => {
      isCurrent = false;
    };
  }, [ruleJson]);

  return preview;
}
