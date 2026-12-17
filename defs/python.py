# ==== al-urdun-al-raqm-al-watani
def _validate_compact(s: str) -> ErrorKind | None:
    # Format only: ten digits. No check digit is applied because none is published.
    return _check_digits(s, 10)
# TESTS
def test_covers_worked_cases() -> None:
    expect("957101234", ErrorKind.LENGTH)
