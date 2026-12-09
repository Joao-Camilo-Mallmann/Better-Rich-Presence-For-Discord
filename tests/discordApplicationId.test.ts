import { expect, test } from "bun:test";
import { isValidDiscordApplicationId } from "../src/utils/discordApplicationId";

test("accepts nonzero 17–20 digit Application IDs within the u64 range", () => {
  expect(isValidDiscordApplicationId("10000000000000000")).toBe(true);
  expect(isValidDiscordApplicationId("12345678901234567890")).toBe(true);
  expect(isValidDiscordApplicationId("18446744073709551615")).toBe(true);
});

test("rejects zero, malformed, and out-of-range Application IDs", () => {
  expect(isValidDiscordApplicationId("")).toBe(false);
  expect(isValidDiscordApplicationId("1234567890123456")).toBe(false);
  expect(isValidDiscordApplicationId("123456789012345678901")).toBe(false);
  expect(isValidDiscordApplicationId("00000000000000000")).toBe(false);
  expect(isValidDiscordApplicationId("18446744073709551616")).toBe(false);
  expect(isValidDiscordApplicationId("99999999999999999999")).toBe(false);
  expect(isValidDiscordApplicationId("1234567890123456x")).toBe(false);
});

test("trims surrounding whitespace without converting the ID to Number", () => {
  expect(isValidDiscordApplicationId(" 18446744073709551615 ")).toBe(true);
});
