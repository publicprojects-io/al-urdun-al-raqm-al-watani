// ==== al-urdun-al-raqm-al-watani
private fun validateCompact(s: String): ErrorKind? {
    // Format only: ten digits. No check digit is applied because none is published.
    return checkDigits(s, 10)
}
// TESTS
@Test
fun coversWorkedCases() {
    expect("957101234", ErrorKind.LENGTH)
}
