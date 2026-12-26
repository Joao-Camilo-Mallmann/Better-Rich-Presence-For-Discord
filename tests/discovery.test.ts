import { expect, test } from "bun:test";
import { type DiscoveredApp, filterApps } from "../src/apps/discovery";

const app = (process_name: string, display_name: string, flags: string): DiscoveredApp => ({
  process_name,
  display_name,
  installed: flags.includes("i"),
  running: flags.includes("r"),
  game: flags.includes("g"),
});

const apps = [
  app("chrome.exe", "Google Chrome", "ir"),
  app("gimp-3.exe", "GIMP", "i"),
  app("my-tool.exe", "My Tool", "r"),
];
const names = (list: DiscoveredApp[]) => list.map((a) => a.display_name);

test("all apps are listed without a filter or search", () => {
  expect(names(filterApps(apps, "all", ""))).toEqual(["Google Chrome", "GIMP", "My Tool"]);
});

test("a filter keeps apps that are both", () => {
  expect(names(filterApps(apps, "running", ""))).toEqual(["Google Chrome", "My Tool"]);
  expect(names(filterApps(apps, "installed", ""))).toEqual(["Google Chrome", "GIMP"]);
});

test("the search looks at the name and the process, within the filter", () => {
  expect(names(filterApps(apps, "all", " CHROME "))).toEqual(["Google Chrome"]);
  expect(names(filterApps(apps, "all", "gimp-3"))).toEqual(["GIMP"]);
  expect(filterApps(apps, "running", "gimp")).toEqual([]);
});
