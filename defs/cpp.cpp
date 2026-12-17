// ==== al-urdun-al-raqm-al-watani
inline std::optional<error_kind> validate_compact(std::string_view s) {
    // Format only: ten digits. No check digit is applied because none is published.
    return check_digits(s, {10});
}
// TESTS
void test_covers_worked_cases() {
    expect("957101234", error_kind::length);
}
