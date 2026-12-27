import { useState } from "react";
import { editableRule, hasDefaultRuleText } from "../apps/ruleText";
import { AppRule } from "../types";

export type TextChoice = "automatic" | "own";

export type Line = "details" | "state";

export type RuleDraft = ReturnType<typeof useRuleDraft>;

/** What the user changed about a rule and has not saved. Without changes it follows
 *  the rule. It outlives the editor, which can be closed and opened meanwhile. */
export function useRuleDraft(rule: AppRule) {
  const [changes, setChanges] = useState<Partial<AppRule>>({});
  const [ownText, setText] = useState<TextChoice | null>(null);
  const [activeLine, setActiveLine] = useState<Line | null>(null);

  const saved = editableRule(rule);
  const values: AppRule = { ...saved, ...changes };
  const text = ownText ?? (hasDefaultRuleText(rule) ? "automatic" : "own");
  const edited: AppRule = {
    ...values,
    // Empty lines mean automatic text. The draft keeps what was typed.
    ...(text === "automatic" && { details: "", state: "" }),
    // The list and Discord need a name.
    display_name: values.display_name.trim() ? values.display_name : rule.display_name,
    // An emptied field is the same as one never filled in.
    client_id: values.client_id || undefined,
    // The switch in the row saves by itself and may have changed meanwhile.
    enabled: rule.enabled,
  };

  return {
    /** What the fields show. */
    values,
    text,
    setText,
    /** The line a placeholder is added to: the one last typed in or clicked, Second line
     *  until then. Focus alone does not count: Tab passes Second line on its way. */
    activeLine,
    setActiveLine,
    /** The rule as it would be saved. */
    edited,
    isEdited: JSON.stringify(edited) !== JSON.stringify(saved),
    patch: (partial: Partial<AppRule>) => setChanges({ ...changes, ...partial }),
    discard: () => {
      setChanges({});
      setText(null);
      setActiveLine(null);
    },
  };
}
