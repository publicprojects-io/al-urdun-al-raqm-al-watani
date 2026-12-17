# National Number (Jordan)

Validate the **National Number** of **Jordan** — الرقم الوطني (al-Raqm al-Waṭanī) (الأردن (al-Urdun)) across
15 programming languages, backed by a single language-neutral specification.

## At a glance

| | |
|---|---|
| Country | Jordan (الأردن (al-Urdun)), ISO 3166 code `JO` |
| Identifier | National Number |
| Native name | الرقم الوطني (al-Raqm al-Waṭanī) |
| Example | `9571012345` (compact form `9571012345`) |
| Check digit | none published; format rules only |
| Error kinds reported | `Characters`, `Length` |

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential. No check digit is published, so only the length and digits can be checked.

**Where to find it:** Printed on the Jordanian national identity card, the family book and the passport.

## Format and validation rules

**Format:** Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential. No check digit is published, so only the length and digits can be checked.

**Rules:** Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; later numbers are sequential. No check digit is published, so only the length and the digits are checked.

Validation is not verification: a valid value is well formed, not proof that the identifier was
issued or belongs to a particular person.

## Specification

- [Language-neutral specification](../specifications/al-urdun-al-raqm-al-watani-with-specifications/spec/index.md)
- [Algorithm (pseudocode)](../specifications/al-urdun-al-raqm-al-watani-with-specifications/spec/algorithm.md)
- [Test vectors (JSON)](../specifications/al-urdun-al-raqm-al-watani-with-specifications/test-vectors.json)
- [National identification number](https://en.wikipedia.org/wiki/National_identification_number)

## Implementations

Every package is standalone, has zero runtime dependencies, and agrees with the Rust reference
crate on every input:

| Language | Package | Documentation | Package spec |
|---|---|---|---|
| C | [`al-urdun-al-raqm-al-watani-c`](al-urdun-al-raqm-al-watani-c/) | [README](al-urdun-al-raqm-al-watani-c/README.md) | [spec](al-urdun-al-raqm-al-watani-c/spec/index.md) |
| C++ | [`al-urdun-al-raqm-al-watani-cpp`](al-urdun-al-raqm-al-watani-cpp/) | [README](al-urdun-al-raqm-al-watani-cpp/README.md) | [spec](al-urdun-al-raqm-al-watani-cpp/spec/index.md) |
| C# | [`al-urdun-al-raqm-al-watani-csharp`](al-urdun-al-raqm-al-watani-csharp/) | [README](al-urdun-al-raqm-al-watani-csharp/README.md) | [spec](al-urdun-al-raqm-al-watani-csharp/spec/index.md) |
| Elixir | [`al-urdun-al-raqm-al-watani-elixir`](al-urdun-al-raqm-al-watani-elixir/) | [README](al-urdun-al-raqm-al-watani-elixir/README.md) | [spec](al-urdun-al-raqm-al-watani-elixir/spec/index.md) |
| Go | [`al-urdun-al-raqm-al-watani-go`](al-urdun-al-raqm-al-watani-go/) | [README](al-urdun-al-raqm-al-watani-go/README.md) | [spec](al-urdun-al-raqm-al-watani-go/spec/index.md) |
| Java | [`al-urdun-al-raqm-al-watani-java`](al-urdun-al-raqm-al-watani-java/) | [README](al-urdun-al-raqm-al-watani-java/README.md) | [spec](al-urdun-al-raqm-al-watani-java/spec/index.md) |
| JavaScript | [`al-urdun-al-raqm-al-watani-javascript`](al-urdun-al-raqm-al-watani-javascript/) | [README](al-urdun-al-raqm-al-watani-javascript/README.md) | [spec](al-urdun-al-raqm-al-watani-javascript/spec/index.md) |
| Kotlin | [`al-urdun-al-raqm-al-watani-kotlin`](al-urdun-al-raqm-al-watani-kotlin/) | [README](al-urdun-al-raqm-al-watani-kotlin/README.md) | [spec](al-urdun-al-raqm-al-watani-kotlin/spec/index.md) |
| PHP | [`al-urdun-al-raqm-al-watani-php`](al-urdun-al-raqm-al-watani-php/) | [README](al-urdun-al-raqm-al-watani-php/README.md) | [spec](al-urdun-al-raqm-al-watani-php/spec/index.md) |
| Python | [`al-urdun-al-raqm-al-watani-python`](al-urdun-al-raqm-al-watani-python/) | [README](al-urdun-al-raqm-al-watani-python/README.md) | [spec](al-urdun-al-raqm-al-watani-python/spec/index.md) |
| Ruby | [`al-urdun-al-raqm-al-watani-ruby`](al-urdun-al-raqm-al-watani-ruby/) | [README](al-urdun-al-raqm-al-watani-ruby/README.md) | [spec](al-urdun-al-raqm-al-watani-ruby/spec/index.md) |
| Rust | [`al-urdun-al-raqm-al-watani-rust`](al-urdun-al-raqm-al-watani-rust/) | [README](al-urdun-al-raqm-al-watani-rust/README.md) | [spec](al-urdun-al-raqm-al-watani-rust/spec/index.md) |
| Swift | [`al-urdun-al-raqm-al-watani-swift`](al-urdun-al-raqm-al-watani-swift/) | [README](al-urdun-al-raqm-al-watani-swift/README.md) | [spec](al-urdun-al-raqm-al-watani-swift/spec/index.md) |
| TypeScript | [`al-urdun-al-raqm-al-watani-typescript`](al-urdun-al-raqm-al-watani-typescript/) | [README](al-urdun-al-raqm-al-watani-typescript/README.md) | [spec](al-urdun-al-raqm-al-watani-typescript/spec/index.md) |
| Zig | [`al-urdun-al-raqm-al-watani-zig`](al-urdun-al-raqm-al-watani-zig/) | [README](al-urdun-al-raqm-al-watani-zig/README.md) | [spec](al-urdun-al-raqm-al-watani-zig/spec/index.md) |

## Privacy and security

A national identifier is personal data. Validate it at the point of entry, store it only where
needed, and keep it out of logs, URLs, analytics, and error messages. None of these packages log,
store, or transmit input, and their errors carry no part of the rejected value.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](../LICENSE.md).
