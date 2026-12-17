# Spec: National Number (Jordan) — Java

- **Package**: `io.publicprojects:al-urdun-al-raqm-al-watani-with-java`
- **Source**: [`src/main/java/io/publicprojects/al_urdun_al_raqm_al_watani/AlUrdunAlRaqmAlWatani.java`](../src/main/java/io/publicprojects/al_urdun_al_raqm_al_watani/AlUrdunAlRaqmAlWatani.java)
- **Status**: implemented
- **Twin**: the Rust crate `al-urdun-al-raqm-al-watani`, whose spec has the same rules and worked examples
- **Rules source**: Lily Design System `al-urdun-al-raqm-al-watani` components and validator; [National identification number](https://en.wikipedia.org/wiki/National_identification_number)

This file is the contract for the package and the source of truth. Where the code, the
Javadoc, the README or the tests disagree with it, this file wins: fix the other file, or
change this spec on purpose and bring the others, and the Rust twin, into line in the same change.

## Identifier

| | |
|---|---|
| Country | Jordan (الأردن (al-Urdun)) |
| ISO 3166 code | `JO` |
| Identifier | National Number |
| Native name | الرقم الوطني (al-Raqm al-Waṭanī) |
| Check digit | none published |

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential. No check digit is published, so only the length and digits can be checked.

Where a person finds it: Printed on the Jordanian national identity card, the family book and the passport.

## Format

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential. No check digit is published, so only the length and digits can be checked.

## Normalization

### `AlUrdunAlRaqmAlWatani.compact(String value) : String`

- The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
- Total over strings; throws `NullPointerException` only for null.
- Idempotent: `compact(compact(x)).equals(compact(x))`.

| Input | `compact` |
|---|---|
| `9571012345` | `9571012345` |

## Contract

### `AlUrdunAlRaqmAlWatani.validate(String value) : Optional<ErrorKind>`

- Validates the compact form; therefore validating `x` and validating `compact(x)` agree.
- Rules: Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; later numbers are sequential. No check digit is published, so only the length and the digits are checked.
- The rules are tried in this order and the first broken is returned:

1. `ErrorKind.CHARACTERS`: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
2. `ErrorKind.LENGTH`: too few or too many characters once separators are removed.

- Nothing is repaired: no trimming to length, padding, re-casing or guessing.
- `Optional.empty()` means well formed, not issued.
- For every string, the result is the same as the Rust crate's `validate`
  (`Ok(())` ↔ `Optional.empty()`, `Err(Error::K)` ↔ `Optional.of(ErrorKind.K)`).

- `AlUrdunAlRaqmAlWatani.isValid(x)` is true exactly when `validate(x)` is empty.
- `AlUrdunAlRaqmAlWatani.parse(x)` throws `IdentifierException` with `kind() == e` exactly when `validate(x)` is `Optional.of(e)`; otherwise it holds `compact(x)`.
- `AlUrdunAlRaqmAlWatani.tryParse(x)` is empty exactly when `parse` would throw.
- `value()` and `toString()` give the compact form; `equals`, `hashCode` and `compareTo` use it.
- The constructor is private.

### Error kinds

| Kind | Description | Reachable in this package |
|---|---|---|
| `ErrorKind.CHARACTERS` | `characters that cannot appear in this identifier` | yes |
| `ErrorKind.LENGTH` | `the wrong number of characters` | yes |
| `ErrorKind.CHECKSUM` | `the check digit or check letter does not match` | no |
| `ErrorKind.DATE` | `an embedded date that is not a real calendar date` | no |
| `ErrorKind.STRUCTURE` | `a structural rule of the scheme is broken` | no |

No error carries any part of the input.

## Worked examples

Each row is asserted by the package's tests, and by the Rust twin's.

| Input | Result |
|---|---|
| `9571012345` | `Optional.empty()` |
| `957101234` | `Optional.of(ErrorKind.LENGTH)` |
| `§571012345` | `Optional.of(ErrorKind.CHARACTERS)` |

## Invariants

- Pure: no I/O, no global state, no locale; the same input always gives the same result.
- Total: no string makes validation fail with anything other than an error kind, including empty
  strings, multi-byte characters at any position and strings of any length.
- No runtime dependencies, no code shared with other packages.
- Errors never echo the input.

## Out of scope

- Whether the identifier was issued, is current, or belongs to a particular person.
- Formatting an identifier for display with separators.
- Other identifiers issued by the same authority with a different shape.

## Change workflow

A change to a rule, a signature or an error condition updates, together and in the same change:

1. this file, and the Rust twin's spec;
2. the code in `src/main/java/io/publicprojects/al_urdun_al_raqm_al_watani/AlUrdunAlRaqmAlWatani.java`, and the Rust twin's;
3. the Javadoc and the README;
4. the tests, including the worked examples table above.

## References

- [National identification number](https://en.wikipedia.org/wiki/National_identification_number)
- Lily Design System `al-urdun-al-raqm-al-watani-input` and `al-urdun-al-raqm-al-watani-view` component documentation.
