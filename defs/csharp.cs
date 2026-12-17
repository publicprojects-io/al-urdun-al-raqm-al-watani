// ==== al-urdun-al-raqm-al-watani
private static E? ValidateCompact(string s)
{
    // Format only: ten digits. No check digit is applied because none is published.
    return CheckDigits(s, 10);
}
// TESTS
/// <summary>Covers worked cases.</summary>
[Fact]
public void CoversWorkedCases()
{
    Assert.Equal(E.Length, Id.Validate("957101234"));
}
