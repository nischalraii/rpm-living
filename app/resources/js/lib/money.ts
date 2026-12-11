/** Stored money is integer paisa (NPR × 100). Display only: grouped rupees, no decimals. */
export function formatNpr(paisa: number): string {
    return `NPR ${Math.round(paisa / 100).toLocaleString('en-US')}`;
}
