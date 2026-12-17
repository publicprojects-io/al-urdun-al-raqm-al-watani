# Spec: National Number (Jordan) — C#

- **Package**: `PublicProjects.AlUrdunAlRaqmAlWatani`
- **Source**: [`src/PublicProjects.AlUrdunAlRaqmAlWatani/AlUrdunAlRaqmAlWatani.cs`](../src/PublicProjects.AlUrdunAlRaqmAlWatani/AlUrdunAlRaqmAlWatani.cs)
- **Status**: implemented
- **Twin**: the Rust crate `al-urdun-al-raqm-al-watani`, whose spec has the same rules and worked examples
- **Rules source**: Lily Design System `al-urdun-al-raqm-al-watani` components and validator; [National identification number](https://en.wikipedia.org/wiki/National_identification_number)

This file is the contract for the package and the source of truth. Where the code, the
XML documentation, the README or the tests disagree with it, this file wins: fix the other file, or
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

### `AlUrdunAlRaqmAlWatani.Compact(string value) : string`

- The identifier with its separators (space, dot, dash, slash) removed; nothing else is touched.
- Total over strings; throws `ArgumentNullException` only for null.
- Idempotent: `Compact(Compact(x)) == Compact(x)`.

| Input | `compact` |
|---|---|
| `9571012345` | `9571012345` |

## Contract

### `AlUrdunAlRaqmAlWatani.Validate(string value) : AlUrdunAlRaqmAlWataniError?`

- Validates the compact form; therefore validating `x` and validating `compact(x)` agree.
- Rules: Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; later numbers are sequential. No check digit is published, so only the length and the digits are checked.
- The rules are tried in this order and the first broken is returned:

1. `AlUrdunAlRaqmAlWataniError.Characters`: a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol.
2. `AlUrdunAlRaqmAlWataniError.Length`: too few or too many characters once separators are removed.

- Nothing is repaired: no trimming to length, padding, re-casing or guessing.
- `null` means well formed, not issued.
- For every string, the result is the same as the Rust crate's `validate`
  (`Ok(())` ↔ `null`, `Err(Error::K)` ↔ `AlUrdunAlRaqmAlWataniError.K`).

- `AlUrdunAlRaqmAlWatani.IsValid(x)` is true exactly when `Validate(x)` is null; it is false for null.
- `AlUrdunAlRaqmAlWatani.Parse(x)` throws `AlUrdunAlRaqmAlWataniException` with `Error == e` exactly when `Validate(x) == e`; otherwise it holds `Compact(x)`.
- `AlUrdunAlRaqmAlWatani.TryParse(x, out id)` returns false exactly when `Parse` would throw.
- `Value` and `ToString()` give the compact form; equality and hashing compare it.
- The constructor is private; `default` holds an empty string and was never validated.

### Error kinds

| Kind | Description | Reachable in this package |
|---|---|---|
| `AlUrdunAlRaqmAlWataniError.Characters` | `characters that cannot appear in this identifier` | yes |
| `AlUrdunAlRaqmAlWataniError.Length` | `the wrong number of characters` | yes |
| `AlUrdunAlRaqmAlWataniError.Checksum` | `the check digit or check letter does not match` | no |
| `AlUrdunAlRaqmAlWataniError.Date` | `an embedded date that is not a real calendar date` | no |
| `AlUrdunAlRaqmAlWataniError.Structure` | `a structural rule of the scheme is broken` | no |

No error carries any part of the input.

## Worked examples

Each row is asserted by the package's tests, and by the Rust twin's.

| Input | Result |
|---|---|
| `9571012345` | `null` |
| `957101234` | `AlUrdunAlRaqmAlWataniError.Length` |
| `§571012345` | `AlUrdunAlRaqmAlWataniError.Characters` |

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
2. the code in `src/PublicProjects.AlUrdunAlRaqmAlWatani/AlUrdunAlRaqmAlWatani.cs`, and the Rust twin's;
3. the XML documentation and the README;
4. the tests, including the worked examples table above.

## References

- [National identification number](https://en.wikipedia.org/wiki/National_identification_number)
- Lily Design System `al-urdun-al-raqm-al-watani-input` and `al-urdun-al-raqm-al-watani-view` component documentation.
