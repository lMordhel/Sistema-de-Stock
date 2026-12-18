/**
 * Human-readable title for a variant in movement and low-stock lists:
 * the product name followed by the variant label, e.g.
 * `"Camisa Oxford · S / Negro"`.
 */
export function variantTitle(
  productName: string,
  variantLabel: string,
): string {
  return `${productName} · ${variantLabel}`;
}
