# al-urdun-al-raqm-al-watani-with-go

Validate the **National Number** of **Jordan** — الرقم الوطني (al-Raqm al-Waṭanī) (الأردن (al-Urdun)) — in Go.

- No runtime dependencies.
- One function to check a value, one type to carry a checked value.
- Every error names the rule that failed.
- Rules and worked examples are written down in a [specification](spec/index.md).
- The Go twin of the Rust crate [`al-urdun-al-raqm-al-watani`](https://github.com/publicprojects-io/al-urdun-al-raqm-al-watani/tree/main/implementations/rust): same rules, same results.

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
go get github.com/publicprojects-io/al-urdun-al-raqm-al-watani/implementations/go
```

The module needs Go 1.22 or later. Import it as `al_urdun_al_raqm_al_watani "github.com/publicprojects-io/al-urdun-al-raqm-al-watani/implementations/go"`.

## Quick start

```go
// A well-formed value passes.
al_urdun_al_raqm_al_watani.Validate("9571012345") // nil
al_urdun_al_raqm_al_watani.IsValid("9571012345") // true

// A malformed value fails with the rule it broke.
errors.Is(al_urdun_al_raqm_al_watani.Validate("§571012345"), al_urdun_al_raqm_al_watani.Characters) // true
```

## Tutorial

### 1. Validate what the user typed

```go
package main

import (
	"fmt"

	al_urdun_al_raqm_al_watani "github.com/publicprojects-io/al-urdun-al-raqm-al-watani/implementations/go"
)

func main() {
	typed := "9571012345"
	if err := al_urdun_al_raqm_al_watani.Validate(typed); err == nil {
		// Accept the value.
		fmt.Println("accepted")
	}
	// Output:
	// accepted
}
```

### 2. Tell the user what is wrong

```go
package main

import (
	"errors"
	"fmt"

	al_urdun_al_raqm_al_watani "github.com/publicprojects-io/al-urdun-al-raqm-al-watani/implementations/go"
)

func main() {
	message := func(err error) string {
		switch {
		case errors.Is(err, al_urdun_al_raqm_al_watani.Characters):
			return "This number contains characters that are not allowed."
		case errors.Is(err, al_urdun_al_raqm_al_watani.Length):
			return "This number has the wrong number of characters."
		case errors.Is(err, al_urdun_al_raqm_al_watani.Checksum):
			return "This number looks mistyped: its check digit does not match."
		case errors.Is(err, al_urdun_al_raqm_al_watani.Date):
			return "The date of birth in this number is not a real date."
		case errors.Is(err, al_urdun_al_raqm_al_watani.Structure):
			return "This number does not follow the issuing rules."
		}
		return "This number is not valid."
	}

	fmt.Println(message(al_urdun_al_raqm_al_watani.Validate("§571012345")))
	// Output:
	// This number contains characters that are not allowed.
}
```

### 3. Keep the validated value

```go
package main

import (
	"fmt"

	al_urdun_al_raqm_al_watani "github.com/publicprojects-io/al-urdun-al-raqm-al-watani/implementations/go"
)

func main() {
	id, err := al_urdun_al_raqm_al_watani.Parse("9571012345")
	if err != nil {
		panic(err)
	}
	fmt.Println(id)
	fmt.Printf("stored %d characters\n", len(id.String()))
	// Output:
	// 9571012345
	// stored 10 characters
}
```

### 4. Normalize before storing

```go
package main

import (
	"fmt"

	al_urdun_al_raqm_al_watani "github.com/publicprojects-io/al-urdun-al-raqm-al-watani/implementations/go"
)

func main() {
	fmt.Println(al_urdun_al_raqm_al_watani.Compact("9571012345"))
	// Output:
	// 9571012345
}
```

### 5. Check many values at once

```go
package main

import (
	"fmt"

	al_urdun_al_raqm_al_watani "github.com/publicprojects-io/al-urdun-al-raqm-al-watani/implementations/go"
)

func main() {
	inputs := []string{"9571012345", "§571012345", ""}
	var accepted []string
	problems := 0
	for _, value := range inputs {
		if al_urdun_al_raqm_al_watani.IsValid(value) {
			accepted = append(accepted, value)
		} else {
			problems++
		}
	}
	fmt.Println(len(accepted), problems)
	// Output:
	// 1 2
}
```

### 6. Catch an invalid value

```go
package main

import (
	"errors"
	"fmt"

	al_urdun_al_raqm_al_watani "github.com/publicprojects-io/al-urdun-al-raqm-al-watani/implementations/go"
)

func main() {
	_, err := al_urdun_al_raqm_al_watani.Parse("§571012345")
	var kind al_urdun_al_raqm_al_watani.ErrorKind
	fmt.Println(errors.As(err, &kind), kind == al_urdun_al_raqm_al_watani.Characters)
	fmt.Println(err)
	// Output:
	// true true
	// characters that cannot appear in this identifier
}
```

## Examples

Every row below is a test in this package.

| Input | Result |
|---|---|
| `9571012345` | `nil` |
| `957101234` | `al_urdun_al_raqm_al_watani.Length` |
| `§571012345` | `al_urdun_al_raqm_al_watani.Characters` |

## Format

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; numbers issued since 2000 are sequential. No check digit is published, so only the length and digits can be checked.

## Validation rules

Ten digits issued by the Civil Status and Passports Department. Numbers issued before 2000 begin with three digits of the year of birth and a sex digit; later numbers are sequential. No check digit is published, so only the length and the digits are checked.

The rules run in order, and the first one broken is reported:

| Kind | Meaning for this identifier | Example input |
|---|---|---|
| `Characters` | a character outside the identifier's alphabet, such as a letter where only digits belong, a lower-case letter, or a symbol | `§571012345` |
| `Length` | too few or too many characters once separators are removed | `957101234` |

Nothing is repaired: a value is never trimmed, padded, re-cased or guessed. A value that breaks a
rule is reported, so the person who typed it can correct it.

## API

| Item | Purpose |
|---|---|
| `Validate(value string) error` | Check a value; on failure, return the `ErrorKind` of the rule it broke. |
| `IsValid(value string) bool` | Check a value when only yes or no matters. |
| `Compact(value string) string` | The normalized form that is validated and stored. |
| `AlUrdunAlRaqmAlWatani` | A validated value: `Parse` (returns an error), `String`, `MarshalText`, `UnmarshalText`; comparable with `==`. |
| `ErrorKind` | `Characters`, `Length`, `Checksum`, `Date`, `Structure`; implements `error`, so `errors.Is` and `errors.As` work. |

Every exported function is total over strings: none panics. Full documentation is in the Go doc comments (`go doc`).

## Design

- **Specification first.** [spec/index.md](spec/index.md) is the contract. A change to a rule
  changes the spec, the code, the Go doc comments and the tests together.
- **Report, never repair.** Invalid input is reported, not corrected.
- **Total.** Validation returns for every string, including empty strings and any Unicode. A
  test feeds it multi-byte characters at every position.
- **Standalone.** No runtime dependencies, and no code shared with the other identifier
  packages in its family: it carries its own copy of every helper it uses.
- **Strict.** `go vet` clean; byte-level ASCII tests, as the Rust crate's.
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
go test ./...   # unit tests, worked examples and the README examples
go vet ./...
```

## References

- [National identification number](https://en.wikipedia.org/wiki/National_identification_number)
- [Specification](spec/index.md)
- Lily Design System `al-urdun-al-raqm-al-watani-input` and `al-urdun-al-raqm-al-watani-view` components, whose documented format
  and validator this package follows.

## License

MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, CC-BY-SA-4.0; see [LICENSE.md](LICENSE.md).
