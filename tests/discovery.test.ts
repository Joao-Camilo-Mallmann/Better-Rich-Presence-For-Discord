import { expect, test } from "bun:test";
import { type DiscoveredApp, groupApps, sharedNames } from "../src/apps/discovery";

const app = (process_name: string, display_name: string, flags = "i"): DiscoveredApp => ({
  process_name,
  display_name,
  installed: flags.includes("i"),
  running: flags.includes("r"),
  game: flags.includes("g"),
});

const apps = [
  app("chrome.exe", "Google Chrome", "ir"),
  app("gimp-3.exe", "GIMP"),
  app("my-tool.exe", "My Tool", "r"),
  app("driver-setup.exe", "Driver Setup"),
  app("slack.exe", "Slack", "ir"),
  app("rocketleague.exe", "Rocket League", "irg"),
];
const known = ["chrome.exe", "gimp-3.exe", "slack.exe"];

/** The names in each group that is not empty. */
const grouped = (search: string, added = ["slack.exe"]) => {
  const groups = groupApps(
    apps,
    search,
    ({ process_name }) => added.includes(process_name),
    ({ process_name }) => known.includes(process_name),
  );
  return Object.fromEntries(
    Object.entries(groups)
      .filter(([, list]) => list.length > 0)
      .map(([name, list]) => [name, list.map((a: DiscoveredApp) => a.display_name)]),
  );
};

test("every app is in one group", () => {
  expect(grouped("")).toEqual({
    // An unknown program the user has open is one they may want.
    open: ["Google Chrome", "My Tool"],
    installed: ["GIMP"],
    added: ["Slack"],
    games: ["Rocket League"],
    others: ["Driver Setup"],
  });
});

test("a game that is in the list can be opened there", () => {
  expect(grouped("rocket", ["rocketleague.exe"])).toEqual({ added: ["Rocket League"] });
});

test("the search looks at the name and the process in every group", () => {
  expect(grouped(" CHROME ")).toEqual({ open: ["Google Chrome"] });
  expect(grouped("gimp-3")).toEqual({ installed: ["GIMP"] });
  expect(grouped("driver")).toEqual({ others: ["Driver Setup"] });
  expect(grouped("nothing")).toEqual({});
});

test("only a name that two apps have needs the file name", () => {
  const twins = [app("a.exe", "Studio"), app("b.exe", "Studio"), app("c.exe", "Other")];
  expect([...sharedNames(twins)]).toEqual(["Studio"]);
});
