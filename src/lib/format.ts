/**
 * Format integer cents as a decimal amount with thousands dots and comma
 * decimals, e.g. `123456` -> `"1.234,56"`. The currency symbol is added by
 * the UI where needed.
 */
export function formatMoney(cents: number): string {
  const rounded = Math.round(cents);
  const negative = rounded < 0;
  const absolute = Math.abs(rounded);
  const integerPart = Math.floor(absolute / 100);
  const decimalPart = absolute % 100;
  const grouped = String(integerPart).replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  const decimals = String(decimalPart).padStart(2, "0");
  return `${negative ? "-" : ""}${grouped},${decimals}`;
}

/**
 * Parse a user-entered amount in currency units (dot or comma decimal) into
 * integer cents. Empty input means zero; invalid input returns NaN.
 */
export function parseMoneyToCents(input: string): number {
  const normalized = input.trim().replace(",", ".");
  if (normalized === "") {
    return 0;
  }
  const value = Number(normalized);
  if (!Number.isFinite(value)) {
    return NaN;
  }
  return Math.round(value * 100);
}
