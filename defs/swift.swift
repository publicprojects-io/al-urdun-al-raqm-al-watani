// ==== al-urdun-al-raqm-al-watani
private func validateCompact(_ s: [UInt8]) -> ErrorKind? {
    // Format only: ten digits. No check digit is applied because none is published.
    checkDigits(s, 10)
}
// TESTS
func testCoversWorkedCases() {
    expect("957101234", .length)
}
