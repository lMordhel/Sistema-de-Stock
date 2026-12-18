import { describe, expect, it } from "vitest";
import { variantTitle } from "./variant";

describe("variantTitle", () => {
  it("joins product name and variant label with a middle dot", () => {
    expect(variantTitle("Camisa Oxford", "S / Negro")).toBe(
      "Camisa Oxford · S / Negro",
    );
  });

  it("keeps the default variant label", () => {
    expect(variantTitle("Agua mineral 500ml", "Único")).toBe(
      "Agua mineral 500ml · Único",
    );
  });
});
