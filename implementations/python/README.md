# al-urdun-al-raqm-al-watani-with-python

Validate the **National Number** of **Jordan** — الرقم الوطني (al-Raqm al-Waṭanī) (الأردن (al-Urdun)) — in Python.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The Python twin of the Rust crate [`al-urdun-al-raqm-al-watani`](https://github.com/publicprojects-io/al-urdun-al-raqm-al-watani/tree/main/implementations/rust): same rules, same results.

## Introduction

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential. No check digit is published, so only the length and digits can be checked.

**Where to find it:** Printed on the Jordanian national identity card, the family book and the passport.

| | |
|---|---|
| Country | Jordan (الأردن (al-Urdun)), ISO 3166 code `JO` |
| Identifier | National Number |
| Native name | الرقم الوطني (al-Raqm al-Waṭanī) |
| Check digit | none published; format rules only |

People mistype identifiers. A check digit, where the scheme has one, catches most single-digit
mistakes and swapped neighbours; format and date rules catch much of the rest. Validating at
the point of entry turns a silent data-quality problem into an immediate, specific message.

Validation is not verification. A valid value is well formed; only the issuing authority can say
whether it was issued, and to whom.

## Installation

```sh
pip install publicprojects-al-urdun-al-raqm-al-watani
```

The package needs Python 3.10 or later and has no dependencies. Import it as `publicprojects_al_urdun_al_raqm_al_watani`; it ships type information (`py.typed`), so mypy and other type checkers see its full API.

## Quick start

```python
from publicprojects_al_urdun_al_raqm_al_watani import ErrorKind, is_valid, validate

# A well-formed value passes.
validate("9571012345")  # None
is_valid("9571012345")  # True

# A malformed value fails with the rule it broke.
validate("§571012345") is ErrorKind.CHARACTERS  # True
```

## Tutorial

### 1. Validate what the user typed

```python
from publicprojects_al_urdun_al_raqm_al_watani import is_valid, validate

typed = "9571012345"
if validate(typed) is None:
    # Accept the value.
    pass
assert is_valid(typed)
```

### 2. Tell the user what is wrong

```python
from publicprojects_al_urdun_al_raqm_al_watani import ErrorKind, validate

messages = {
    ErrorKind.CHARACTERS: "This number contains characters that are not allowed.",
    ErrorKind.LENGTH: "This number has the wrong number of characters.",
    ErrorKind.CHECKSUM: "This number looks mistyped: its check digit does not match.",
    ErrorKind.DATE: "The date of birth in this number is not a real date.",
    ErrorKind.STRUCTURE: "This number does not follow the issuing rules.",
}

error = validate("§571012345")
assert error is not None
assert messages[error] == "This number contains characters that are not allowed."
```

### 3. Keep the validated value

```python
from publicprojects_al_urdun_al_raqm_al_watani import AlUrdunAlRaqmAlWatani

number = AlUrdunAlRaqmAlWatani.parse("9571012345")
assert number.value == "9571012345"
assert str(number) == "9571012345"
assert f"stored {len(number.value)} characters" == "stored 10 characters"
```

### 4. Normalize before storing

```python
from publicprojects_al_urdun_al_raqm_al_watani import compact

assert compact("9571012345") == "9571012345"
```

### 5. Check many values at once

```python
from publicprojects_al_urdun_al_raqm_al_watani import is_valid, validate

inputs = ["9571012345", "§571012345", ""]
accepted = [value for value in inputs if is_valid(value)]
assert accepted == ["9571012345"]

problems = sum(1 for value in inputs if validate(value) is not None)
assert problems == 2
```

### 6. Catch an invalid value

```python
from publicprojects_al_urdun_al_raqm_al_watani import (
    AlUrdunAlRaqmAlWatani,
    ErrorKind,
    IdentifierError,
)

try:
    AlUrdunAlRaqmAlWatani.parse("§571012345")
except IdentifierError as error:
    assert error.kind is ErrorKind.CHARACTERS
    assert str(error) == ErrorKind.CHARACTERS.description
else:
    raise AssertionError("expected IdentifierError")

assert AlUrdunAlRaqmAlWatani.try_parse("§571012345") is None
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `9571012345` | `None` |
| `957101234` | `ErrorKind.LENGTH` |
| `§571012345` | `ErrorKind.CHARACTERS` |

## Format

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential. No check digit is published, so only the length and digits can be checked.

## Validation rules

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; later numbers are sequential. No check digit is published, so only the length and the digits are checked.

The rules run in order, and the first one broken is reported:

| Kind | Meaning for this identifier | Example input |
|---|---|---|
| `ErrorKind.CHARACTERS` | a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol | `§571012345` |
| `ErrorKind.LENGTH` | too few or too many characters once separators are removed | `957101234` |

Nothing is repaired: a value is never trimmed, padded, re-cased or guessed. A value that breaks a
rule is reported, so the person who typed it can correct it.

## API

| Item | Purpose |
|---|---|
| `validate(value: str) -> ErrorKind | None` | Check a value; on failure, name the rule it broke. |
| `is_valid(value: str) -> bool` | Check a value when only yes or no matters. |
| `compact(value: str) -> str` | The normalized form that is validated and stored. |
| `AlUrdunAlRaqmAlWatani` | A validated, immutable value: `AlUrdunAlRaqmAlWatani(value)` or `AlUrdunAlRaqmAlWatani.parse(value)` (raise `IdentifierError`), `AlUrdunAlRaqmAlWatani.try_parse(value)` (returns `None`), `.value`, `str()`; equality, hashing and ordering use the compact form. |
| `ErrorKind` | Enum `CHARACTERS`, `LENGTH`, `CHECKSUM`, `DATE`, `STRUCTURE`; `.description` gives a fixed description. |
| `IdentifierError` | Raised by `parse`; `.kind` names the rule. Subclass of `ValueError`. |

A value that is not a `str` is a programming error, not invalid data: every function raises `TypeError` for it. Full documentation is in the docstrings (`help(publicprojects_al_urdun_al_raqm_al_watani)`).

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the docstrings and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** Fully typed (`mypy --strict`), `ruff` clean; ASCII-only character tests (never `str.isdigit`, which accepts other scripts), as the Rust crate's byte tests.
- **Same as Rust.** Results match the Rust crate `al-urdun-al-raqm-al-watani` for every input.

## Privacy and security

A national identifier is personal data, and in many countries a sensitive one. Validate it where
it is entered; store it only where it is needed; keep it out of logs, URLs, analytics and error
messages. This package never logs, stores or transmits anything, and its errors carry no part
of the input.

## Limitations

- A valid value is well formed, not necessarily issued, current or belonging to the person who
  presents it. Only the issuing authority can confirm that.
- Only published rules are applied. This scheme publishes no check-digit algorithm, so format rules are all that can be checked.
- Rules follow the scheme as documented in the references below; issuing practice can change.

## Development

```sh
pytest                  # unit tests, worked examples and the README examples
mypy                    # strict type check of src and tests
ruff check && ruff format --check
```

## References

- [National identification number](https://en.wikipedia.org/wiki/National_identification_number)
- [Specification](spec/index.md)
- Lily Design System `al-urdun-al-raqm-al-watani-input` and `al-urdun-al-raqm-al-watani-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
