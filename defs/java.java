// ==== al-urdun-al-raqm-al-watani
private static ErrorKind validateCompact(String s) {
    // Format only: ten digits. No check digit is applied because none is published.
    return checkDigits(s, 10);
}
// TESTS
@Test
void coversWorkedCases() {
    expect("957101234", ErrorKind.LENGTH);
}
