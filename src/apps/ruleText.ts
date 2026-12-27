import type { AppRule } from "../types";

/** Whether the first line only says the app's name. */
function hasDefaultDetails(rule: AppRule): boolean {
  const details = rule.details.trim().toLowerCase();
  return details === "" || details === rule.display_name.trim().toLowerCase();
}

/** Whether the rule has no text of its own, so Discord shows automatic text. Must
 *  match `rule_has_default_text` in `domain/presence.rs`. */
export function hasDefaultRuleText(rule: AppRule): boolean {
  const state = rule.state.trim().toLowerCase();
  return hasDefaultDetails(rule) && (state === "" || state === "working");
}

/** What the editor starts with. Text that is not the user's is left out: a first
 *  line with only the name, "Working" under it, and "auto" for the image. */
export function editableRule(rule: AppRule): AppRule {
  return {
    ...rule,
    details: hasDefaultDetails(rule) ? "" : rule.details,
    state: hasDefaultRuleText(rule) ? "" : rule.state,
    // Empty means the app's icon too.
    large_image: rule.large_image === "auto" ? "" : rule.large_image,
    client_id: rule.client_id || undefined,
  };
}

/** Whether a field under "More options" is in use. */
export function usesMoreOptions(rule: AppRule): boolean {
  return (
    (rule.large_image !== "" && rule.large_image !== "auto") || Boolean(rule.client_id)
  );
}
