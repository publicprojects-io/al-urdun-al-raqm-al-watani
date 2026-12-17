// ==== al-urdun-al-raqm-al-watani
// EXAMPLE: "9571012345"
/// Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000
/// begin with three digits of the year of birth and a sex digit; later numbers are sequential.
/// No check digit is published, so only the length and the digits are checked.
fn validate_compact(s: &str) -> Result<(), E> {
    // Format only: ten digits. No check digit is applied because none is published.
    check_digits(s, &[10])
}
// TESTS
#[test]
fn covers_worked_cases() {
    assert_eq!(validate("957101234"), Err(E::Length));
}
