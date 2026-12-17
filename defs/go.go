// ==== al-urdun-al-raqm-al-watani
func validateCompact(s string) ErrorKind {
	// Format only: ten digits. No check digit is applied because none is published.
	return checkDigits(s, 10)
}
// TESTS
func TestCoversWorkedCases(t *testing.T) {
	expect(t, "957101234", Length)
}
