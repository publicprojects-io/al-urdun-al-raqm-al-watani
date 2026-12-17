# al-urdun-al-raqm-al-watani-with-cpp

Validate the **National Number** of **Jordan** — الرقم الوطني (al-Raqm al-Waṭanī) (الأردن (al-Urdun)) — in C++.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The C++ twin of the Rust crate [`al-urdun-al-raqm-al-watani`](https://github.com/publicprojects-io/al-urdun-al-raqm-al-watani/tree/main/implementations/rust): same rules, same results.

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

The library is a single header, `include/publicprojects/al_urdun_al_raqm_al_watani.hpp`: copy it into your
project, or let CMake fetch it and link the target `publicprojects::al_urdun_al_raqm_al_watani`:

```cmake
include(FetchContent)
FetchContent_Declare(al_urdun_al_raqm_al_watani
  GIT_REPOSITORY https://github.com/publicprojects-io/al-urdun-al-raqm-al-watani.git
  GIT_TAG implementations/cpp/v0.1.1
  SOURCE_SUBDIR implementations/cpp)
FetchContent_MakeAvailable(al_urdun_al_raqm_al_watani)
target_link_libraries(your_target PRIVATE publicprojects::al_urdun_al_raqm_al_watani)
```

After `cmake --install`, `find_package(al_urdun_al_raqm_al_watani CONFIG REQUIRED)` provides the same target.

The library needs C++17 or later and only the standard library. Include it as `#include <publicprojects/al_urdun_al_raqm_al_watani.hpp>`; everything is in the namespace `publicprojects::al_urdun_al_raqm_al_watani`, so it can be used alongside the other identifier libraries of this family.

## Quick start

```cpp
#include <publicprojects/al_urdun_al_raqm_al_watani.hpp>

namespace id = publicprojects::al_urdun_al_raqm_al_watani;

// A well-formed value passes.
id::validate("9571012345"); // std::nullopt
id::is_valid("9571012345"); // true

// A malformed value fails with the rule it broke.
id::validate("§571012345"); // id::error_kind::characters
```

## Tutorial

### 1. Validate what the user typed

```cpp
#include <publicprojects/al_urdun_al_raqm_al_watani.hpp>

#include <cassert>
#include <string>
#include <string_view>
#include <vector>

namespace id = publicprojects::al_urdun_al_raqm_al_watani;

int main() {
    const std::string typed = "9571012345";
    if (const auto error = id::validate(typed); !error) {
        // No rule is broken: accept the value.
    }
    assert(id::is_valid(typed));
}
```

### 2. Tell the user what is wrong

```cpp
#include <publicprojects/al_urdun_al_raqm_al_watani.hpp>

#include <cassert>
#include <string>
#include <string_view>
#include <vector>

namespace id = publicprojects::al_urdun_al_raqm_al_watani;

int main() {
    const auto message = [](id::error_kind error) -> std::string_view {
        switch (error) {
        case id::error_kind::characters:
            return "This number contains characters that are not allowed.";
        case id::error_kind::length:
            return "This number has the wrong number of characters.";
        case id::error_kind::checksum:
            return "This number looks mistyped: its check digit does not match.";
        case id::error_kind::date:
            return "The date of birth in this number is not a real date.";
        case id::error_kind::structure:
            return "This number does not follow the issuing rules.";
        }
        return "This number is not valid.";
    };

    const auto error = id::validate("§571012345");
    assert(error && message(*error) == "This number contains characters that are not allowed.");
}
```

### 3. Keep the validated value

```cpp
#include <publicprojects/al_urdun_al_raqm_al_watani.hpp>

#include <cassert>
#include <string>
#include <string_view>
#include <vector>

namespace id = publicprojects::al_urdun_al_raqm_al_watani;

int main() {
    const id::identifier parsed = id::identifier::parse("9571012345");
    assert(parsed.value() == "9571012345");
    assert(parsed.value().size() == 10);
}
```

### 4. Normalize before storing

```cpp
#include <publicprojects/al_urdun_al_raqm_al_watani.hpp>

#include <cassert>
#include <string>
#include <string_view>
#include <vector>

namespace id = publicprojects::al_urdun_al_raqm_al_watani;

int main() {
    assert(id::compact("9571012345") == "9571012345");
}
```

### 5. Check many values at once

```cpp
#include <publicprojects/al_urdun_al_raqm_al_watani.hpp>

#include <cassert>
#include <string>
#include <string_view>
#include <vector>

namespace id = publicprojects::al_urdun_al_raqm_al_watani;

int main() {
    const std::vector<std::string> inputs = {"9571012345", "§571012345", ""};
    std::vector<std::string> accepted;
    int problems = 0;
    for (const std::string& value : inputs) {
        if (id::is_valid(value)) {
            accepted.push_back(value);
        } else {
            ++problems;
        }
    }
    assert(accepted.size() == 1 && accepted[0] == "9571012345");
    assert(problems == 2);
}
```

### 6. Catch an invalid value

```cpp
#include <publicprojects/al_urdun_al_raqm_al_watani.hpp>

#include <cassert>
#include <string>
#include <string_view>
#include <vector>

namespace id = publicprojects::al_urdun_al_raqm_al_watani;

int main() {
    try {
        static_cast<void>(id::identifier::parse("§571012345"));
        assert(false && "parse accepted an invalid value");
    } catch (const id::identifier_error& e) {
        assert(e.kind() == id::error_kind::characters);
        assert(std::string_view(e.what()) == "characters that cannot appear in this identifier");
    }
    assert(!id::identifier::try_parse("§571012345"));
}
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `9571012345` | `std::nullopt` |
| `957101234` | `error_kind::length` |
| `§571012345` | `error_kind::characters` |

## Format

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential. No check digit is published, so only the length and digits can be checked.

## Validation rules

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; later numbers are sequential. No check digit is published, so only the length and the digits are checked.

The rules run in order, and the first one broken is reported:

| Kind | Meaning for this identifier | Example input |
|---|---|---|
| `error_kind::characters` | a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol | `§571012345` |
| `error_kind::length` | too few or too many characters once separators are removed | `957101234` |

Nothing is repaired: a value is never trimmed, padded, re-cased or guessed. A value that breaks a
rule is reported, so the person who typed it can correct it.

## API

| Item | Purpose |
|---|---|
| `validate(std::string_view) -> std::optional<error_kind>` | Check a value; on failure, name the rule it broke. |
| `is_valid(std::string_view) -> bool` | Check a value when only yes or no matters. |
| `compact(std::string_view) -> std::string` | The normalized form that is validated and stored. |
| `identifier` | A validated value: `parse` (throws), `try_parse` (returns `std::optional`), `value`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `std::hash`. |
| `error_kind` | `characters`, `length`, `checksum`, `date`, `structure`; `describe(error_kind)` gives a fixed description. |
| `identifier_error` | Thrown by `identifier::parse`; derives from `std::invalid_argument`; `kind()` names the rule broken. |

Every function is total over strings: only `identifier::parse` throws, and only `identifier_error` (or `std::bad_alloc`). The input is read as bytes, as Rust reads a `&str`; UTF-8 is expected but never required. Full documentation is in the header's Doxygen comments.

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the Doxygen comments and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Header-only.** One header, no dependencies beyond the C++17 standard library, no macros, no global state; private helpers live in the namespace `detail`.
- **Strict.** Built and tested with `-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow`, and again under AddressSanitizer and UndefinedBehaviorSanitizer; byte-level ASCII tests that never consult the locale, as the Rust crate's.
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
make test   # strict warnings, then AddressSanitizer and UBSan; unit tests, worked examples and the README examples
cmake -S . -B build/cmake && cmake --build build/cmake && ctest --test-dir build/cmake
```

## References

- [National identification number](https://en.wikipedia.org/wiki/National_identification_number)
- [Specification](spec/index.md)
- Lily Design System `al-urdun-al-raqm-al-watani-input` and `al-urdun-al-raqm-al-watani-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
