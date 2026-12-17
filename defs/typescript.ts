// ==== al-urdun-al-raqm-al-watani
function validateCompact(s: string): ErrorKind | null {
    // Format only: ten digits. No check digit is applied because none is published.
    return checkDigits(s, [10]);
}
// TESTS
test("covers worked cases", () => {
    expect(validate("957101234")).toEqual({ valid: false, error: "Length" });
});
