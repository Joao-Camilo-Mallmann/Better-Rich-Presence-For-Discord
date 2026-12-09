const MAX_U64 = "18446744073709551615";

export function isValidDiscordApplicationId(value: string): boolean {
  const normalized = value.trim();
  if (!/^\d{17,20}$/.test(normalized)) return false;

  const significantDigits = normalized.replace(/^0+/, "");
  if (!significantDigits) return false;
  if (significantDigits.length < 20) return true;

  return significantDigits <= MAX_U64;
}
