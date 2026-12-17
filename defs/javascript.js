// ==== al-urdun-al-raqm-al-watani
function validateCompact(s) {
    // Format only: ten digits. No check digit is applied because none is published.
    return checkDigits(s, [10]);
}
// TESTS
test("covers worked cases", () => {
    assert.deepEqual(validate("957101234"), { valid: false, error: "Length" });
});
