// ==== al-urdun-al-raqm-al-watani
/// The longest compact form a valid value can have.
const max_compact_length: usize = 10;

fn validateCompact(s: []const u8) ?ErrorKind {
    // Format only: ten digits. No check digit is applied because none is published.
    return checkDigits(s, &.{10});
}
// TESTS
test "covers_worked_cases" {
    try expect("957101234", .length);
}
