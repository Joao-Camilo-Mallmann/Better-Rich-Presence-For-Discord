import { expect, test } from "bun:test";
import {
  findByExecutable,
  findByIdOrExecutable,
  findCoveringRule,
} from "../src/apps/catalog";
import type { AppRule } from "../src/types";

function rule(processName: string): AppRule {
  return {
    process_name: processName,
    display_name: processName,
    details: "",
    state: "",
    large_image: "auto",
    enabled: true,
  } as AppRule;
}

test("Chrome and Excel are found as themselves", () => {
  expect(findByExecutable("chrome.exe")?.name).toBe("Google Chrome");
  expect(findByExecutable("excel.exe")?.id).toBe("excel");
});

test("a process name ignores case, spaces and .exe", () => {
  expect(findByExecutable(" MSEDGE.EXE ")?.id).toBe("edge");
  expect(findByExecutable("msedge")?.id).toBe("edge");
});

test("GIMP is found under the file names of its versions", () => {
  for (const name of ["gimp.exe", "gimp-3.exe", "gimp-2.10.exe", "gimp-3.0"]) {
    expect(findByExecutable(name)?.id).toBe("gimp");
  }
});

test("a process named like a web app is not that web app", () => {
  for (const name of ["make", "render", "expo"]) {
    expect(findByExecutable(name)).toBeUndefined();
    expect(findByIdOrExecutable(name)?.id).toBe(name);
  }
});

test("a rule covers the other executables of its app", () => {
  const rules = [rule("claude_code"), rule("teams.exe")];
  expect(findCoveringRule(rules, "ms-teams.exe")?.process_name).toBe("teams.exe");
  expect(findCoveringRule(rules, "Teams.exe")?.process_name).toBe("teams.exe");
  expect(findCoveringRule(rules, "slack.exe")).toBeUndefined();
  expect(findCoveringRule(rules, "claude_code")).toBeUndefined();
});
