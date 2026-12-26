//! Edits of the Apps list. Each returns whether there is something to save.

use crate::domain::rule::AppRule;

fn position(rules: &[AppRule], process_name: &str) -> Option<usize> {
    rules.iter().position(|r| r.process_name == process_name)
}

/// Replaces the rule with the same process name.
pub fn update(rules: &mut [AppRule], rule: AppRule) -> bool {
    match position(rules, &rule.process_name) {
        Some(index) => {
            rules[index] = rule;
            true
        }
        None => false,
    }
}

/// Appends a rule unless its process name is already in the list.
pub fn add(rules: &mut Vec<AppRule>, rule: AppRule) -> bool {
    if position(rules, &rule.process_name).is_some() {
        return false;
    }
    rules.push(rule);
    true
}

pub fn delete(rules: &mut Vec<AppRule>, process_name: &str) -> bool {
    rules.retain(|r| r.process_name != process_name);
    true
}

/// Puts the named rules first, in that order; rules not named keep theirs.
pub fn reorder(rules: &mut [AppRule], order: &[String]) -> bool {
    let rank = |rule: &AppRule| {
        order
            .iter()
            .position(|name| *name == rule.process_name)
            .unwrap_or(order.len())
    };
    rules.sort_by_key(rank);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(name: &str) -> AppRule {
        AppRule::new(name, name, "", "", "auto")
    }

    fn names(rules: &[AppRule]) -> Vec<&str> {
        rules.iter().map(|r| r.process_name.as_str()).collect()
    }

    #[test]
    fn add_appends_and_refuses_the_same_name() {
        let mut rules = vec![rule("code.exe")];
        assert!(add(&mut rules, rule("firefox.exe")));
        assert!(!add(&mut rules, rule("code.exe")));
        assert_eq!(names(&rules), ["code.exe", "firefox.exe"]);
    }

    #[test]
    fn update_replaces_in_place_and_ignores_unknown_names() {
        let mut rules = vec![rule("code.exe"), rule("firefox.exe")];
        let mut edited = rule("code.exe");
        edited.state = "Reviewing".to_string();
        assert!(update(&mut rules, edited));
        assert_eq!(rules[0].state, "Reviewing");
        assert!(!update(&mut rules, rule("gimp")));
        assert_eq!(names(&rules), ["code.exe", "firefox.exe"]);
    }

    #[test]
    fn delete_removes_the_rule() {
        let mut rules = vec![rule("code.exe"), rule("firefox.exe")];
        assert!(delete(&mut rules, "code.exe"));
        assert_eq!(names(&rules), ["firefox.exe"]);
    }

    #[test]
    fn reorder_keeps_rules_that_were_not_named() {
        let mut rules = vec![rule("a"), rule("b"), rule("c"), rule("d")];
        let order = ["c", "gone", "a"].map(str::to_string);
        assert!(reorder(&mut rules, &order));
        assert_eq!(names(&rules), ["c", "a", "b", "d"]);
    }
}
