import { describe, expect, it } from "vitest";
import { formatMoney, parseMoneyToCents } from "./format";

describe("formatMoney", () => {
  it("formats zero cents", () => {
    expect(formatMoney(0)).toBe("0,00");
  });

  it("formats cents with thousands separator and comma decimals", () => {
    expect(formatMoney(123456)).toBe("1.234,56");
  });

  it("formats amounts below one unit", () => {
    expect(formatMoney(5)).toBe("0,05");
  });

  it("formats millions and negative amounts", () => {
    expect(formatMoney(123456789)).toBe("1.234.567,89");
    expect(formatMoney(-123456)).toBe("-1.234,56");
  });
});

describe("parseMoneyToCents", () => {
  it("parses decimal input with dot", () => {
    expect(parseMoneyToCents("1234.56")).toBe(123456);
  });

  it("parses decimal input with comma", () => {
    expect(parseMoneyToCents("1234,56")).toBe(123456);
  });

  it("treats empty input as zero", () => {
    expect(parseMoneyToCents("")).toBe(0);
  });

  it("returns NaN for invalid input", () => {
    expect(Number.isNaN(parseMoneyToCents("abc"))).toBe(true);
  });
});
